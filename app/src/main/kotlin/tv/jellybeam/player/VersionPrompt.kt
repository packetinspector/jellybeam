package tv.jellybeam.player

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.runCatchingCancellable
import uniffi.jellybeam_core.VersionRow

/**
 * docs/07 Several versions: the one place that asks which version to play, before the owner hears of
 * the play, so asking never touches the player, PiP, music or a group. Main thread only.
 */
internal class VersionPrompt(private val gateway: CoreGateway, private val tracker: PlaybackActivityTracker, private val scope: CoroutineScope) {
    /** What the picker shows; [rows] is empty while they load and once that [failed]. */
    data class Prompt(val itemId: String, val fromStart: Boolean, val title: String = "", val rows: List<VersionRow> = emptyList(), val failed: Boolean = false)

    private val _prompt = MutableStateFlow<Prompt?>(null)
    val prompt: StateFlow<Prompt?> = _prompt
    private var job: Job? = null

    /** A press in the app: the newest one wins, and a title already playing expands without asking. */
    fun play(itemId: String, fromStart: Boolean) {
        cancel()
        val action = newIntentAction(tracker.liveHandle()?.liveItemId?.invoke(), itemId, fromStart, startMs = null, group = false)
        if (action == NewIntentAction.Expand || !gateway.severalVersionsSeen()) return arrive(itemId, fromStart)
        job = scope.launch {
            val choice = runCatchingCancellable { gateway.needsVersionChoice(itemId) }.getOrDefault(false)
            ensureActive()
            if (choice) ask(itemId, fromStart, orPlay = true) else arrive(itemId, fromStart)
        }
    }

    /** docs/19 §1.1: "Play another version". */
    fun choose(itemId: String) {
        cancel()
        job = scope.launch { ask(itemId, fromStart = false, orPlay = false) }
    }

    fun pick(row: VersionRow) {
        val asked = _prompt.value ?: return
        arrive(asked.itemId, asked.fromStart || row.resumeTicks == 0L, TrackRequest(row.id, null, null))
    }

    fun cancel() {
        job?.cancel()
        _prompt.value = null
    }

    /** [orPlay]: a Play press on a title the server no longer lists several versions of just plays. */
    private suspend fun ask(itemId: String, fromStart: Boolean, orPlay: Boolean) {
        _prompt.value = Prompt(itemId, fromStart)
        val detail = runCatchingCancellable { gateway.getItemDetail(itemId) }.getOrNull()
        // A call that fails after a cancel still throws its own failure, not the cancellation.
        currentCoroutineContext().ensureActive()
        val rows = detail?.versions.orEmpty()
        if (orPlay && detail != null && rows.isEmpty()) return arrive(itemId, fromStart)
        _prompt.value = Prompt(itemId, fromStart, detail?.name.orEmpty(), rows, failed = rows.isEmpty())
    }

    private fun arrive(itemId: String, fromStart: Boolean, tracks: TrackRequest? = null) {
        _prompt.value = null
        tracker.arrive(Req.Kind.Play(itemId, if (fromStart) Req.Start.Beginning else Req.Start.Resume, tracks), Req.Origin.InApp)
    }
}
