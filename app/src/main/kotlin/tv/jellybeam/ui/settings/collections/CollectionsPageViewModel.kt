package tv.jellybeam.ui.settings.collections

import androidx.compose.ui.input.key.Key
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.SettingsStore
import tv.jellybeam.data.runCatchingCancellable
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.HomeCollection
import uniffi.jellybeam_core.Settings
import uniffi.jellybeam_core.SortOrder

private const val POSTERS_PER_ROW = 4u

/** The Collections page's one owner: it reads the list on each page open and writes each changed choice at once. */
internal class CollectionsPageViewModel(
    private val gateway: CoreGateway,
    private val settingsStore: SettingsStore,
) : ViewModel() {

    private val _state = MutableStateFlow(CollectionsPageState())
    val state: StateFlow<CollectionsPageState> = _state.asStateFlow()

    private var loadJob: Job? = null

    /** A newer open cancels the older read, so only the latest one publishes. */
    fun open() {
        loadJob?.cancel()
        _state.value = CollectionsPageState()
        loadJob = viewModelScope.launch {
            val opened = runCatchingCancellable {
                gateway.homeCollectionPicker()?.let { openedPage(it, settingsStore.load().homeCollections) }
            }.getOrNull()
            _state.value = opened ?: CollectionsPageState(load = PageLoad.FAILED)
        }
    }

    /** Applies one key press and writes a changed choice; returns the effect the page itself carries out. */
    fun press(key: Key, repeatCount: Int): CollectionsEffect? {
        val before = _state.value
        val (next, effect) = pressCollections(before, key, repeatCount)
        _state.value = next
        if (next.chosen != before.chosen) {
            // UNDISPATCHED: the store publishes before this returns, so a reopened page reads this choice.
            viewModelScope.launch(start = CoroutineStart.UNDISPATCHED) {
                settingsStore.update { it.withHomeCollections(next.accountKey, next.chosen) }
            }
        }
        return effect
    }

    fun letterShown() = _state.update { it.copy(jump = null) }

    /** A chosen row's first posters. */
    suspend fun posters(collectionId: String): List<Card> = runCatchingCancellable {
        gateway.children(collectionId, SortOrder.INDEX_NUMBER, 0u, POSTERS_PER_ROW)
    }.getOrDefault(emptyList())
}

/** [order] becomes [accountKey]'s rows, once per id; other accounts' entries stay. */
internal fun Settings.withHomeCollections(accountKey: String, order: List<ChosenCollection>): Settings {
    val others = homeCollections.filter { it.accountKey != accountKey }
    return copy(homeCollections = others + order.distinctBy { it.id }.map { HomeCollection(accountKey, it.id, it.name) })
}
