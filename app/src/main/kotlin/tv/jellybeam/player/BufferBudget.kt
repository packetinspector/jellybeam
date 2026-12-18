package tv.jellybeam.player

import androidx.media3.common.C
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.LoadControl
import androidx.media3.exoplayer.analytics.PlayerId
import androidx.media3.exoplayer.source.TrackGroupArray
import androidx.media3.exoplayer.trackselection.ExoTrackSelection
import androidx.media3.exoplayer.upstream.DefaultAllocator
import tv.jellybeam.AppGraph

/** docs/18 §5.5: the one source of the buffer's numbers; level 0 is the fixed budget and each counted rebuffer doubles it. */
object BufferBudget {
    const val MIN_MS = 15_000L
    const val MAX_MS = 60_000L
    const val TARGET_BYTES = 64L * 1024 * 1024
    const val MAX_LEVEL = 3
    private const val MIN_MARGIN_BYTES = 8L * 1024 * 1024

    fun floorMediaMs(speed: Float): Long = (BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS * maxOf(speed, 1f)).toLong()

    fun minMediaMs(speed: Float, level: Int): Long = minOf((MIN_MS * maxOf(speed, 1f)).toLong(), maxMs(level))

    fun maxMs(level: Int): Long = MAX_MS shl level

    fun targetBytes(level: Int): Long = TARGET_BYTES shl level

    fun capBytes(level: Int, ceiling: Long): Long = minOf(targetBytes(level), ceiling)

    /** The heap the rest of the app leaves free, less a margin, so a raised level can't run the app out of memory. */
    fun ceilingBytes(maxHeap: Long, totalHeap: Long, freeHeap: Long, allocatorHeldBytes: Long): Long =
        (maxHeap - (totalHeap - freeHeap - allocatorHeldBytes) - maxOf(MIN_MARGIN_BYTES, maxHeap / 8)).coerceAtLeast(0L)

    /** Media3's DefaultLoadControl.heapHasEnoughHeadroomForPrioritizeTimeOverSizeThreshold: the heap can grow or has 4 % free. */
    fun heapHeadroom(maxHeap: Long, totalHeap: Long, freeHeap: Long, unusedAllocatorBytes: Long): Boolean =
        totalHeap < maxHeap || freeHeap + unusedAllocatorBytes >= maxHeap / 25

    /** Between min and max the last decision holds, so a reached cap waits for the buffer to drain below the min. */
    fun shouldLoad(
        wasLoading: Boolean,
        bufferedMediaMs: Long,
        speed: Float,
        allocated: Long,
        level: Int,
        ceiling: Long,
        heapHeadroom: Boolean,
    ): Boolean = when {
        bufferedMediaMs < floorMediaMs(speed) -> heapHeadroom
        bufferedMediaMs < minMediaMs(speed, level) -> heapHeadroom && allocated < ceiling
        bufferedMediaMs >= maxMs(level) || allocated >= capBytes(level, ceiling) -> false
        else -> wasLoading
    }

    data class Rebuffers(val level: Int, val seenMs: Long)

    /** Only a new rebuffer that ran the buffer dry counts; a track switch or decoder re-init stalls with media buffered. */
    fun nextLevel(level: Int, lastSeenRebufferMs: Long, newRebufferMs: Long, bufferedPlayoutMs: Long): Rebuffers = when {
        newRebufferMs == C.TIME_UNSET || newRebufferMs == lastSeenRebufferMs -> Rebuffers(level, lastSeenRebufferMs)
        bufferedPlayoutMs >= BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS -> Rebuffers(level, newRebufferMs)
        else -> Rebuffers(minOf(level + 1, MAX_LEVEL), newRebufferMs)
    }
}

/**
 * docs/18 §5.5: [DefaultLoadControl] whose loading decision is [BufferBudget]'s; start thresholds come from [BufferingInfo]
 * so the OSD's percent toward resume can't drift. Fields other than [level] are playback-thread only.
 */
@androidx.annotation.OptIn(UnstableApi::class)
class AdaptiveLoadControl(private val allocator: DefaultAllocator) : DefaultLoadControl(
    allocator,
    BufferBudget.MIN_MS.toInt(), BufferBudget.MIN_MS.toInt(), BufferBudget.MAX_MS.toInt(), BufferBudget.MAX_MS.toInt(),
    BufferingInfo.INITIAL_RESUME_THRESHOLD_MS.toInt(), BufferingInfo.INITIAL_RESUME_THRESHOLD_MS.toInt(),
    BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS.toInt(), BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS.toInt(),
    BufferBudget.TARGET_BYTES.toInt(),
    /* prioritizeTimeOverSizeThresholds = */ true, true,
    /* backBufferDurationMs = */ 0, /* retainBackBufferFromKeyframe = */ false, emptyMap(),
) {
    /** Written on the playback thread only; read by the stats sheet on the main thread. */
    @Volatile
    var level = 0
        private set

    /** Set by [reset] on the main thread, consumed by [onStopped] on the playback thread after any raise in flight. */
    @Volatile
    private var resetPending = false
    private var seenRebufferMs = C.TIME_UNSET
    private var isLoading = false
    private var retainedTarget = Long.MAX_VALUE

    /** Media3 asks this while rebuffering, when a long load may never reach [shouldContinueLoading] in time to see the rebuffer. */
    override fun shouldStartPlayback(parameters: LoadControl.Parameters): Boolean {
        observe(parameters)
        return super.shouldStartPlayback(parameters)
    }

    override fun shouldContinueLoading(parameters: LoadControl.Parameters): Boolean {
        observe(parameters)
        val bufferedMs = parameters.bufferedDurationUs / 1_000L
        val runtime = Runtime.getRuntime()
        val headroom = BufferBudget.heapHeadroom(
            runtime.maxMemory(), runtime.totalMemory(), runtime.freeMemory(), allocator.unusedBytesAllocated.toLong(),
        )
        val ceiling = ceilingBytes()
        // docs/18 §5.5: spare segments are trimmed as soon as the ceiling falls below the retained target.
        if (BufferBudget.capBytes(level, ceiling) < retainedTarget) applyTarget(announce = false)
        isLoading = BufferBudget.shouldLoad(
            isLoading, bufferedMs, parameters.playbackSpeed, allocator.totalBytesAllocated.toLong(), level, ceiling, headroom,
        )
        return isLoading
    }

    /** Media3 sets the allocator to the fixed 64 MiB here; the level's cap replaces it. */
    override fun onTracksSelected(
        parameters: LoadControl.Parameters,
        trackGroups: TrackGroupArray,
        trackSelections: Array<ExoTrackSelection?>,
    ) {
        super.onTracksSelected(parameters, trackGroups, trackSelections)
        applyTarget(announce = false)
    }

    /** docs/18 §5.5: the session stops, so the next video starts at level 0; a reload within a session keeps its level. */
    fun reset() {
        resetPending = true
    }

    /** Media3 also stops on its own errors; only a session stop ([reset]) clears the level. */
    override fun onStopped(playerId: PlayerId) {
        super.onStopped(playerId)
        if (!resetPending) return
        resetPending = false
        level = 0
        seenRebufferMs = C.TIME_UNSET
        isLoading = false
    }

    /** Playback thread: counts a new rebuffer that ran the buffer dry. */
    private fun observe(parameters: LoadControl.Parameters) {
        val current = level
        val playoutMs = (parameters.bufferedDurationUs / 1_000L / parameters.playbackSpeed).toLong()
        val next = BufferBudget.nextLevel(current, seenRebufferMs, parameters.lastRebufferRealtimeMs, playoutMs)
        seenRebufferMs = next.seenMs
        if (next.level != current) {
            level = next.level
            applyTarget(announce = true)
        }
    }

    /** The byte cap now, for the stats sheet and the allocator's retained target. */
    fun capBytes(): Long = BufferBudget.capBytes(level, ceilingBytes())

    fun ceilingBytes(): Long {
        val runtime = Runtime.getRuntime()
        // DefaultAllocator's getters lock the allocator, so holding it makes the pair one snapshot.
        val held = synchronized(allocator) { allocator.totalBytesAllocated.toLong() + allocator.unusedBytesAllocated }
        return BufferBudget.ceilingBytes(runtime.maxMemory(), runtime.totalMemory(), runtime.freeMemory(), held)
    }

    private fun applyTarget(announce: Boolean) {
        val ceiling = ceilingBytes()
        val cap = BufferBudget.capBytes(level, ceiling)
        allocator.setTargetBufferSize(cap.toInt())
        retainedTarget = cap
        // docs/21 §2.1: one line per level change, never per load decision.
        if (announce) {
            AppGraph.diag.event("player.bufferBudget") {
                num("level", level.toLong())
                num("targetMiB", cap shr 20)
                num("ceilingMiB", ceiling shr 20)
            }
        }
    }
}
