package tv.jellybeam.player

import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.exoplayer.LoadControl
import androidx.media3.exoplayer.analytics.PlayerId
import androidx.media3.exoplayer.source.MediaSource
import androidx.media3.exoplayer.source.SinglePeriodTimeline
import androidx.media3.exoplayer.upstream.DefaultAllocator
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** docs/18: Media3 calls shouldContinueLoading with lastRebufferRealtimeMs set while it rebuffers (ExoPlayerImplInternal.updateRebufferingState). */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
class AdaptiveLoadControlTest {
    private val control = AdaptiveLoadControl(DefaultAllocator(true, C.DEFAULT_BUFFER_SEGMENT_SIZE))

    /** A real one-period timeline: [DefaultLoadControl.shouldStartPlayback] looks the period up in it. */
    private val timeline = SinglePeriodTimeline(C.TIME_UNSET, true, false, false, null, MediaItem.EMPTY)

    private fun params(bufferedMs: Long, lastRebufferMs: Long = C.TIME_UNSET) = LoadControl.Parameters(
        PlayerId.UNSET,
        timeline,
        MediaSource.MediaPeriodId(timeline.getUidOfPeriod(0)),
        /* playbackPositionUs = */ 0L,
        bufferedMs * 1_000L,
        /* playbackSpeed = */ 1f,
        /* playWhenReady = */ true,
        /* rebuffering = */ lastRebufferMs != C.TIME_UNSET,
        /* targetLiveOffsetUs = */ C.TIME_UNSET,
        lastRebufferMs,
    )

    @Test
    fun `a mid-play rebuffer raises the level once, and a new video resets it`() {
        control.shouldContinueLoading(params(bufferedMs = 500L, lastRebufferMs = 1_000L))
        control.shouldContinueLoading(params(bufferedMs = 800L, lastRebufferMs = 1_000L))
        assertEquals(1, control.level)
        control.shouldContinueLoading(params(bufferedMs = 500L, lastRebufferMs = 9_000L))
        assertEquals(2, control.level)

        control.reset()
        control.onStopped(PlayerId.UNSET)
        assertEquals(0, control.level)
    }

    @Test
    fun `a rebuffer seen only while waiting to start still raises the level`() {
        control.shouldStartPlayback(params(bufferedMs = 300L, lastRebufferMs = 4_000L))
        assertEquals(1, control.level)
        control.shouldStartPlayback(params(bufferedMs = 1_500L, lastRebufferMs = 4_000L))
        control.shouldContinueLoading(params(bufferedMs = 1_500L, lastRebufferMs = 4_000L))
        assertEquals("one rebuffer counts once across both calls", 1, control.level)
    }

    /** docs/18 §5.5 table: a session stop marks the reset, Media3's stop applies it. */
    @Test
    fun `a session stop resets the level when Media3 stops`() {
        raiseOnce()
        control.reset()
        assertEquals("nothing changes before Media3 stops", 1, control.level)
        control.onStopped(PlayerId.UNSET)
        assertEquals(0, control.level)
    }

    /** docs/18 §5.5 table: Media3's own error stop, a reload or a retry never lowers the level. */
    @Test
    fun `a stop without a session reset keeps the level`() {
        raiseOnce()
        control.onStopped(PlayerId.UNSET)
        assertEquals(1, control.level)
    }

    /** docs/18 §5.5 table: a raise still in flight when the session stops never reaches the next video. */
    @Test
    fun `a raise between the reset and Media3's stop does not survive`() {
        control.reset()
        raiseOnce()
        control.onStopped(PlayerId.UNSET)
        assertEquals(0, control.level)
    }

    private fun raiseOnce() {
        control.shouldContinueLoading(params(bufferedMs = 500L, lastRebufferMs = 1_000L))
        assertEquals(1, control.level)
    }
}
