package tv.jellybeam.ui.settings

import tv.jellybeam.MainDispatcherRule
import kotlinx.coroutines.Dispatchers
import tv.jellybeam.data.FakeCoreGateway
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.SettingsStore
import tv.jellybeam.data.defaultTestSettings
import androidx.lifecycle.ViewModelStore
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import uniffi.jellybeam_core.HomeCollection
import uniffi.jellybeam_core.HomeCollectionPicker
import uniffi.jellybeam_core.HomeLayout
import uniffi.jellybeam_core.LanguageSettings
import uniffi.jellybeam_core.OsdDetailSetting
import uniffi.jellybeam_core.PickableCollection
import uniffi.jellybeam_core.PlaybackQuality
import uniffi.jellybeam_core.ResumeArt
import uniffi.jellybeam_core.SegmentAction
import uniffi.jellybeam_core.Settings
import uniffi.jellybeam_core.SubtitleModeSetting
import uniffi.jellybeam_core.StillWatchingMode
import uniffi.jellybeam_core.SubtitleColorPreset
import uniffi.jellybeam_core.SubtitlePositionPreset
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot

/** [DiagnosticsController] test double (docs/21 §6) -- never touches [tv.jellybeam.AppGraph]. */
private class FakeDiagnosticsController : DiagnosticsController {
    val setDiagnosticLoggingCalls = mutableListOf<Boolean>()
    val setCrashReportsCalls = mutableListOf<Boolean>()
    var discardCrashCallCount = 0
        private set
    var clearDiagnosticsCallCount = 0
        private set
    var crashPendingValue = false

    override fun setDiagnosticLoggingEnabled(enabled: Boolean) {
        setDiagnosticLoggingCalls.add(enabled)
    }

    override fun setCrashReportsEnabled(enabled: Boolean) {
        setCrashReportsCalls.add(enabled)
    }

    override fun discardCrash() {
        discardCrashCallCount++
        crashPendingValue = false
    }

    override fun clearDiagnostics() {
        clearDiagnosticsCallCount++
        crashPendingValue = false
    }

    override fun crashPending(): Boolean = crashPendingValue
}

class SettingsViewModelTest {

    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    private val movies = ViewSnapshot(id = "view-movies", name = "Movies", kind = ViewKind.LIBRARY)
    private val shows = ViewSnapshot(id = "view-shows", name = "TV Shows", kind = ViewKind.LIBRARY)

    @Test
    fun `rapid edits persist in input order behind a suspended write`() = runTest {
        val seeded = defaultTestSettings()
        val fake = FakeCoreGateway(settings = seeded)
        val releaseFirst = CompletableDeferred<Unit>()
        val started = mutableListOf<Settings>()
        val persisted = mutableListOf<Settings>()
        val gateway = object : CoreGateway by fake {
            override suspend fun setSettings(settings: Settings) {
                started += settings
                if (started.size == 1) releaseFirst.await()
                persisted += settings
            }
        }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipBack(30u)
        viewModel.selectSkipForward(60u)

        val first = seeded.copy(skipBackSecs = 30u)
        val latest = first.copy(skipForwardSecs = 60u)
        assertEquals(latest, viewModel.state.value.settings)
        assertEquals(listOf(first), started)
        assertTrue(persisted.isEmpty())

        releaseFirst.complete(Unit)
        testScheduler.runCurrent()

        assertEquals(listOf(first, latest), persisted)
    }

    // ---- defaultSettings() placeholder --------------------------------

    @Test
    fun `defaultSettings defaults osdDetail to FULL`() {
        assertEquals(OsdDetailSetting.FULL, defaultSettings().osdDetail)
    }

    // ---- Loading (rows reflect getSettings/views on entry) ----------------

    @Test
    fun `state loads the whole settings record and the full view list on entry`() = runTest {
        val seeded = defaultTestSettings().copy(nextUpRewatching = true, skipBackSecs = 30u)
        val gateway = FakeCoreGateway(viewsList = listOf(movies, shows), settings = seeded)

        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        assertFalse(viewModel.state.value.isLoading)
        assertEquals(seeded, viewModel.state.value.settings)
        assertEquals(listOf(movies, shows), viewModel.state.value.views)
    }

    /** docs/13: the retained screen offers a library added on the server after it was first opened. */
    @Test
    fun `a library list that changes later reaches the open screen`() = runTest {
        val gateway = FakeCoreGateway(viewsList = listOf(movies))
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)
        assertEquals(listOf(movies), viewModel.state.value.views)
        gateway.publishViews(listOf(movies, shows))
        assertEquals(listOf(movies, shows), viewModel.state.value.views)
    }

    // ---- Toggle rows write the whole record, one field changed -----------

    @Test
    fun `toggling next-up rewatching flips only that field and writes the whole record`() = runTest {
        val seeded = defaultTestSettings().copy(nextUpRewatching = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleNextUpRewatching()

        val expected = seeded.copy(nextUpRewatching = true)
        assertEquals(expected, viewModel.state.value.settings)
        assertEquals(listOf(expected), gateway.setSettingsCalls)
    }

    @Test
    fun `toggling hide-watched-in-latest flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(hideWatchedInLatest = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleHideWatchedInLatest()

        assertEquals(seeded.copy(hideWatchedInLatest = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(hideWatchedInLatest = true), gateway.setSettingsCalls.single())
    }

    @Test
    fun `toggling show-virtual-episodes flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(showVirtualEpisodes = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleShowVirtualEpisodes()

        assertEquals(seeded.copy(showVirtualEpisodes = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(showVirtualEpisodes = true), gateway.setSettingsCalls.single())
    }

    @Test
    fun `toggling autoplay enabled flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(autoplayEnabled = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleAutoplayEnabled()

        assertFalse(viewModel.state.value.settings.autoplayEnabled)
        // Every other field must be untouched by the write-through.
        assertEquals(seeded.copy(autoplayEnabled = false), viewModel.state.value.settings)
    }

    // ---- Library toggle: add/remove from hiddenLibraryIds -----------------

    @Test
    fun `toggling a shown library hides it (adds to hiddenLibraryIds)`() = runTest {
        val seeded = defaultTestSettings().copy(hiddenLibraryIds = emptyList())
        val gateway = FakeCoreGateway(viewsList = listOf(movies, shows), settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleLibraryVisibility(movies.id)

        assertEquals(listOf(movies.id), viewModel.state.value.settings.hiddenLibraryIds)
    }

    @Test
    fun `toggling an already-hidden library shows it again (removes from hiddenLibraryIds)`() = runTest {
        val seeded = defaultTestSettings().copy(hiddenLibraryIds = listOf(movies.id, shows.id))
        val gateway = FakeCoreGateway(viewsList = listOf(movies, shows), settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleLibraryVisibility(movies.id)

        assertEquals(listOf(shows.id), viewModel.state.value.settings.hiddenLibraryIds)
    }

    // ---- Chip rows select a value directly, write the whole record --------

    @Test
    fun `selecting a next-up cutoff chip sets that value exactly`() = runTest {
        val seeded = defaultTestSettings().copy(nextUpCutoffDays = null)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectNextUpCutoff(90u)

        assertEquals(90u, viewModel.state.value.settings.nextUpCutoffDays)
    }

    @Test
    fun `selecting a background writes its key and nothing else`() = runTest {
        val seeded = defaultTestSettings()
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectBackground("nero")

        assertEquals(seeded.copy(backgroundColor = "nero"), gateway.setSettingsCalls.single())
        assertEquals("nero", viewModel.state.value.settings.backgroundColor)
    }

    @Test
    fun `selecting an accent writes its key and nothing else, and no write happens before it`() = runTest {
        val seeded = defaultTestSettings().copy(accentColor = "pistacchio")
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)
        assertTrue(gateway.setSettingsCalls.isEmpty())

        viewModel.selectAccent("oceano")

        assertEquals(seeded.copy(accentColor = "oceano"), gateway.setSettingsCalls.single())
        assertEquals("oceano", viewModel.state.value.settings.accentColor)
    }

    @Test
    fun `selecting a shelf size chip sets that value exactly`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings().copy(homeShelfSize = 20u))
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectHomeShelfSize(30u)

        assertEquals(30u, viewModel.state.value.settings.homeShelfSize)
    }

    @Test
    fun `selecting a resume art chip sets that value exactly`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings().copy(homeResumeArt = ResumeArt.EPISODE))
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectHomeResumeArt(ResumeArt.SERIES_THUMB)

        assertEquals(ResumeArt.SERIES_THUMB, viewModel.state.value.settings.homeResumeArt)
        assertEquals(ResumeArt.SERIES_THUMB, gateway.setSettingsCalls.single().homeResumeArt)
    }

    @Test
    fun `the favorites row toggle flips the home setting`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings().copy(homeShowFavorites = true))
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleHomeShowFavorites()

        assertEquals(false, viewModel.state.value.settings.homeShowFavorites)
    }

    @Test
    fun `selecting Off for next-up cutoff sets it back to null`() = runTest {
        val seeded = defaultTestSettings().copy(nextUpCutoffDays = 365u)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectNextUpCutoff(null)

        assertNull(viewModel.state.value.settings.nextUpCutoffDays)
    }

    @Test
    fun `selecting a skip-back chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipBackSecs = 10u)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipBack(30u)

        assertEquals(seeded.copy(skipBackSecs = 30u), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a skip-forward chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipForwardSecs = 10u)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipForward(60u)

        assertEquals(seeded.copy(skipForwardSecs = 60u), viewModel.state.value.settings)
    }

    @Test
    fun `selecting an autoplay-delay chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(autoplayDelaySecs = 5u)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectAutoplayDelay(30u)

        assertEquals(seeded.copy(autoplayDelaySecs = 30u), viewModel.state.value.settings)
    }

    // ---- Playback › Quality (docs/18-playback-quality.md §1/§3) -----------

    @Test
    fun `selectPlaybackQuality persists the chosen mode`() = runTest {
        val seeded = defaultTestSettings().copy(playbackQuality = PlaybackQuality.DirectPlay)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectPlaybackQuality(PlaybackQuality.Auto)
        assertEquals(seeded.copy(playbackQuality = PlaybackQuality.Auto), viewModel.state.value.settings)

        viewModel.selectPlaybackQuality(PlaybackQuality.Cap(maxBps = 8_000_000u))
        assertEquals(
            seeded.copy(playbackQuality = PlaybackQuality.Cap(maxBps = 8_000_000u)),
            viewModel.state.value.settings,
        )
    }

    // ---- "Still watching?" group (docs/feature-dev/spec-still-watching-and-lan-discovery.md
    // Feature A) ----

    @Test
    fun `selecting a still-watching mode chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(
            stillWatching = defaultTestSettings().stillWatching.copy(mode = StillWatchingMode.AFTER_EPISODES),
        )
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStillWatchingMode(StillWatchingMode.AFTER_HOURS)

        assertEquals(
            seeded.copy(stillWatching = seeded.stillWatching.copy(mode = StillWatchingMode.AFTER_HOURS)),
            viewModel.state.value.settings,
        )
    }

    @Test
    fun `selecting a still-watching episodes chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(
            stillWatching = defaultTestSettings().stillWatching.copy(episodes = 3u),
        )
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStillWatchingEpisodes(5u)

        assertEquals(
            seeded.copy(stillWatching = seeded.stillWatching.copy(episodes = 5u)),
            viewModel.state.value.settings,
        )
    }

    @Test
    fun `selecting a still-watching hours chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(
            stillWatching = defaultTestSettings().stillWatching.copy(hours = 3f),
        )
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStillWatchingHours(2f)

        assertEquals(
            seeded.copy(stillWatching = seeded.stillWatching.copy(hours = 2f)),
            viewModel.state.value.settings,
        )
    }

    @Test
    fun `selecting a still-watching timeout chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(
            stillWatching = defaultTestSettings().stillWatching.copy(timeoutSecs = 120u),
        )
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStillWatchingTimeout(60u)

        assertEquals(
            seeded.copy(stillWatching = seeded.stillWatching.copy(timeoutSecs = 60u)),
            viewModel.state.value.settings,
        )
    }

    @Test
    fun `toggling still-watching reset-on-input writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(
            stillWatching = defaultTestSettings().stillWatching.copy(resetOnInput = true),
        )
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleStillWatchingResetOnInput()

        assertEquals(
            seeded.copy(stillWatching = seeded.stillWatching.copy(resetOnInput = false)),
            viewModel.state.value.settings,
        )
    }

    @Test
    fun `selecting a startup-screen chip stores that view's id`() = runTest {
        val seeded = defaultTestSettings().copy(startupScreenViewId = null)
        val gateway = FakeCoreGateway(viewsList = listOf(movies, shows), settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStartupScreen(shows.id)

        assertEquals(shows.id, viewModel.state.value.settings.startupScreenViewId)
    }

    @Test
    fun `selecting Home for startup screen stores null`() = runTest {
        val seeded = defaultTestSettings().copy(startupScreenViewId = movies.id)
        val gateway = FakeCoreGateway(viewsList = listOf(movies, shows), settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectStartupScreen(null)

        assertNull(viewModel.state.value.settings.startupScreenViewId)
    }

    // ---- Subtitle style rows (docs/09-settings-plan.md subtitle appearance) --

    @Test
    fun `selecting a subtitle scale chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(subtitleScale = 1.0f)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitleScale(1.5f)

        assertEquals(seeded.copy(subtitleScale = 1.5f), viewModel.state.value.settings)
        assertEquals(seeded.copy(subtitleScale = 1.5f), gateway.setSettingsCalls.single())
    }

    @Test
    fun `selecting a subtitle position chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(subtitlePosition = SubtitlePositionPreset.DEFAULT)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitlePosition(SubtitlePositionPreset.HIGHEST)

        assertEquals(seeded.copy(subtitlePosition = SubtitlePositionPreset.HIGHEST), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a subtitle mode writes only that language field`() = runTest {
        val seeded = defaultTestSettings().copy(language = LanguageSettings(audio = "jpn", subtitle = "eng", subtitleMode = SubtitleModeSetting.DEFAULT))
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitleMode(SubtitleModeSetting.ALWAYS)

        val expected = seeded.copy(language = seeded.language.copy(subtitleMode = SubtitleModeSetting.ALWAYS))
        assertEquals(expected, viewModel.state.value.settings)
        assertEquals(expected, gateway.setSettingsCalls.single())
    }

    @Test
    fun `selecting a subtitle language writes only that language field and Any clears it`() = runTest {
        val seeded = defaultTestSettings().copy(language = LanguageSettings(audio = "jpn", subtitle = null, subtitleMode = SubtitleModeSetting.ALWAYS))
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitleLanguage("fre")
        assertEquals(seeded.copy(language = seeded.language.copy(subtitle = "fre")), viewModel.state.value.settings)

        viewModel.selectSubtitleLanguage(null)
        assertEquals(seeded, viewModel.state.value.settings)
    }

    @Test
    fun `selecting an audio language writes only that language field and Any clears it`() = runTest {
        val seeded = defaultTestSettings().copy(language = LanguageSettings(audio = null, subtitle = "eng", subtitleMode = SubtitleModeSetting.ONLY_FORCED))
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectAudioLanguage("jpn")
        assertEquals(seeded.copy(language = seeded.language.copy(audio = "jpn")), viewModel.state.value.settings)

        viewModel.selectAudioLanguage(null)
        assertEquals(seeded, viewModel.state.value.settings)
    }

    @Test
    fun `toggling subtitle bold flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(subtitleBold = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleSubtitleBold()

        assertTrue(viewModel.state.value.settings.subtitleBold)
        assertEquals(seeded.copy(subtitleBold = true), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a subtitle background opacity chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(subtitleBackgroundOpacity = 0.0f)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitleBackgroundOpacity(0.75f)

        assertEquals(seeded.copy(subtitleBackgroundOpacity = 0.75f), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a subtitle color chip writes only that field`() = runTest {
        val seeded = defaultTestSettings()
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSubtitleColor(SubtitleColorPreset.LIGHT_GREEN)

        assertEquals(seeded.copy(subtitleColor = SubtitleColorPreset.LIGHT_GREEN), viewModel.state.value.settings)
    }

    @Test
    fun `toggling system subtitle style flips only that field`() = runTest {
        val seeded = defaultTestSettings()
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleSubtitleUseSystemStyle()

        assertEquals(seeded.copy(subtitleUseSystemStyle = true), viewModel.state.value.settings)
    }

    @Test
    fun `toggling full styling flips only that field`() = runTest {
        val seeded = defaultTestSettings()
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleSubtitleFullAssStyling()

        assertEquals(seeded.copy(subtitleFullAssStyling = true), viewModel.state.value.settings)
    }

    // ---- Skip-segment rows (docs/09-settings-plan.md skip-segment settings) --

    @Test
    fun `selecting a skip-intro action writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipIntro = SegmentAction.ASK)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipIntro(SegmentAction.OFF)

        assertEquals(seeded.copy(skipIntro = SegmentAction.OFF), viewModel.state.value.settings)
        assertEquals(seeded.copy(skipIntro = SegmentAction.OFF), gateway.setSettingsCalls.single())
    }

    @Test
    fun `selecting a skip-outro action writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipOutro = SegmentAction.ASK)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipOutro(SegmentAction.AUTO_SKIP)

        assertEquals(seeded.copy(skipOutro = SegmentAction.AUTO_SKIP), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a skip-recap action writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipRecap = SegmentAction.ASK)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipRecap(SegmentAction.OFF)

        assertEquals(seeded.copy(skipRecap = SegmentAction.OFF), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a skip-preview action writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipPreview = SegmentAction.ASK)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipPreview(SegmentAction.AUTO_SKIP)

        assertEquals(seeded.copy(skipPreview = SegmentAction.AUTO_SKIP), viewModel.state.value.settings)
    }

    @Test
    fun `selecting a skip-commercial action writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(skipCommercial = SegmentAction.AUTO_SKIP)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectSkipCommercial(SegmentAction.ASK)

        assertEquals(seeded.copy(skipCommercial = SegmentAction.ASK), viewModel.state.value.settings)
    }

    // ---- Clock --------------------------------------------------------

    @Test
    fun `toggling show clock flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(showClock = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleShowClock()

        assertEquals(seeded.copy(showClock = false), viewModel.state.value.settings)
        assertEquals(seeded.copy(showClock = false), gateway.setSettingsCalls.single())
    }

    // ---- Advanced: tolerate mislabeled codec levels ------------------------

    @Test
    fun `toggling tolerate mislabeled levels flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(tolerateMislabeledLevels = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleTolerateMislabeledLevels()

        assertEquals(seeded.copy(tolerateMislabeledLevels = false), viewModel.state.value.settings)
        assertEquals(seeded.copy(tolerateMislabeledLevels = false), gateway.setSettingsCalls.single())
    }

    // ---- Advanced: preload on focus ----------------------------------------

    @Test
    fun `toggling preload on focus flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(preloadOnFocus = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.togglePreloadOnFocus()

        assertEquals(seeded.copy(preloadOnFocus = false), viewModel.state.value.settings)
        assertEquals(seeded.copy(preloadOnFocus = false), gateway.setSettingsCalls.single())
    }

    // ---- Mini player (docs/17-mini-player.md) ------------------------------

    @Test
    fun `toggleMiniPlayer flips the flag and persists`() = runTest {
        val seeded = defaultTestSettings().copy(miniPlayerEnabled = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleMiniPlayer()

        assertEquals(seeded.copy(miniPlayerEnabled = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(miniPlayerEnabled = true), gateway.setSettingsCalls.single())
    }

    // ---- Allow remote control (docs/31 §8) ----------------------------------

    @Test
    fun `toggleRemoteControl turns the default-on flag off and persists`() = runTest {
        val seeded = defaultTestSettings().copy(remoteControlEnabled = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleRemoteControl()

        assertEquals(seeded.copy(remoteControlEnabled = false), viewModel.state.value.settings)
        assertEquals(seeded.copy(remoteControlEnabled = false), gateway.setSettingsCalls.single())
    }

    @Test
    fun `toggleDlnaRenderer turns the default-off flag on and persists`() = runTest {
        val seeded = defaultTestSettings().copy(dlnaRenderer = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleDlnaRenderer()

        assertEquals(seeded.copy(dlnaRenderer = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(dlnaRenderer = true), gateway.setSettingsCalls.single())
    }

    // ---- Normalize volume (docs/29 §1) -----------------------------------

    // ---- Collection rows (docs/07 §1) -------------------------------------

    private val savedRows = listOf(
        HomeCollection("acct-other", "x1", "Their set"),
        HomeCollection("acct-test", "b1", "Old name"),
        HomeCollection("acct-test", "gone", "Saved name"),
        HomeCollection("acct-test", "a1", "Alpha"),
    )
    private val livePicker = HomeCollectionPicker(
        accountKey = "acct-test",
        collections = listOf(
            PickableCollection(id = "a1", name = "Alpha", letter = "A", count = 2u),
            PickableCollection(id = "b1", name = "Beta", letter = "B", count = 1u),
        ),
        complete = true,
        alwaysFirst = emptyList(),
    )

    @Test
    fun `with no collection saved the Home section reads no collection list`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings()).apply { homeCollectionPickerValue = livePicker }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.homeSectionOpened()

        assertEquals(0, gateway.homeCollectionPickerCalls)
        assertEquals(emptyList<String>(), viewModel.state.value.chosenCollections)
    }

    @Test
    fun `with collections saved each opening of the Home section reads this account's rows once, under live names`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings().copy(homeCollections = savedRows)).apply { homeCollectionPickerValue = livePicker }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)
        assertEquals("nothing is read before the section opens", 0, gateway.homeCollectionPickerCalls)
        assertNull(viewModel.state.value.chosenCollections)

        viewModel.homeSectionOpened()
        assertEquals(1, gateway.homeCollectionPickerCalls)
        assertEquals(listOf("Beta", "Saved name", "Alpha"), viewModel.state.value.chosenCollections)

        viewModel.homeSectionOpened()
        assertEquals(2, gateway.homeCollectionPickerCalls)
    }

    @Test
    fun `a collection list that cannot be read shows no count, not zero`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings().copy(homeCollections = savedRows))
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)
        viewModel.homeSectionOpened()
        assertEquals(1, gateway.homeCollectionPickerCalls)
        assertNull(viewModel.state.value.chosenCollections)
    }

    @Test
    fun `collection rows are offered on Classic only, with a Collections library or a choice of this account`() {
        val boxsets = ViewSnapshot(id = "view-sets", name = "Collections", kind = ViewKind.LIBRARY, collectionType = "boxsets")
        val settings = defaultTestSettings().copy(homeCollections = savedRows)
        fun shown(layout: HomeLayout, views: List<ViewSnapshot>, chosen: List<String>) =
            collectionRowsShown(SettingsUiState(settings = settings.copy(homeLayout = layout), views = views, chosenCollections = chosen))

        assertTrue(shown(HomeLayout.CLASSIC, listOf(movies, boxsets), emptyList()))
        assertTrue(shown(HomeLayout.CLASSIC, listOf(movies), listOf("Alpha")))
        assertFalse(shown(HomeLayout.CLASSIC, listOf(movies, shows), emptyList()))
        assertFalse(shown(HomeLayout.QUICK_VIEW, listOf(boxsets), listOf("Alpha")))
    }

    @Test
    fun `with Classic off the Home section reads no collection list, whatever is saved`() = runTest {
        val seeded = defaultTestSettings().copy(homeCollections = savedRows, homeLayout = HomeLayout.QUICK_VIEW)
        val gateway = FakeCoreGateway(settings = seeded).apply { homeCollectionPickerValue = livePicker }
        SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main).homeSectionOpened()
        assertEquals(0, gateway.homeCollectionPickerCalls)
    }

    @Test
    fun `the summary numbers the rows in Home's order and is empty until they are read`() {
        assertEquals("1 Beta · 2 Alpha", collectionRowsSummary(listOf("Beta", "Alpha")))
        assertEquals("", collectionRowsSummary(emptyList()))
        assertEquals("", collectionRowsSummary(null))
    }

    @Test
    fun `toggling the collection shuffle flips only that field`() = runTest {
        val seeded = defaultTestSettings().copy(homeCollections = savedRows, homeCollectionsShuffle = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleHomeCollectionsShuffle()

        assertEquals(listOf(seeded.copy(homeCollectionsShuffle = true)), gateway.setSettingsCalls)
    }

    @Test
    fun `the Normalize volume switch is hidden until Playback opens on a library whose audio carried a gain`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings()).apply { musicHasNormalizationGainResult = true }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        assertFalse("nothing read before the section opens", normalizationRowShown(viewModel.state.value))
        viewModel.playbackSectionOpened()
        assertTrue(normalizationRowShown(viewModel.state.value))
    }

    @Test
    fun `without a seen gain the switch stays hidden, unless it is already on`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings())
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)
        viewModel.playbackSectionOpened()
        assertFalse(normalizationRowShown(viewModel.state.value))
        assertTrue(
            "an on switch stays reachable so it can be turned off",
            normalizationRowShown(SettingsUiState(settings = defaultTestSettings().copy(normalizationEnabled = true))),
        )
    }

    @Test
    fun `music rows show normalize when seen and the visualizer rows only where it can draw`() {
        assertEquals(MusicSettingsRows(normalize = false, visualizer = false), musicSettingsRows(false, false))
        assertEquals(MusicSettingsRows(normalize = true, visualizer = false), musicSettingsRows(true, false))
        assertEquals(MusicSettingsRows(normalize = true, visualizer = true), musicSettingsRows(true, true))
    }

    @Test
    fun `toggleNormalization flips the flag, default off, and persists`() = runTest {
        val seeded = defaultTestSettings()
        assertFalse(seeded.normalizationEnabled)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.toggleNormalization()

        assertEquals(seeded.copy(normalizationEnabled = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(normalizationEnabled = true), gateway.setSettingsCalls.single())
    }

    // ---- OSD detail (docs/jellybeam-osd-handoff/handoff/JELLYBEAM-TV-OSD-SPEC.md §§7/11) ----

    @Test
    fun `selecting an OSD detail chip writes only that field`() = runTest {
        val seeded = defaultTestSettings().copy(osdDetail = OsdDetailSetting.FULL)
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.selectOsdDetail(OsdDetailSetting.MINIMAL)

        assertEquals(seeded.copy(osdDetail = OsdDetailSetting.MINIMAL), viewModel.state.value.settings)
        assertEquals(seeded.copy(osdDetail = OsdDetailSetting.MINIMAL), gateway.setSettingsCalls.single())
    }

    @Test
    fun `FFmpeg audio toggles independently write only their codec preference`() = runTest {
        val seeded = defaultTestSettings()
        val gateway = FakeCoreGateway(settings = seeded)
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), ioDispatcher = Dispatchers.Main)

        viewModel.togglePreferFfmpegTrueHd()
        assertEquals(seeded.copy(preferFfmpegTrueHd = true), viewModel.state.value.settings)

        viewModel.togglePreferFfmpegDts()
        assertEquals(
            seeded.copy(preferFfmpegTrueHd = true, preferFfmpegDts = true),
            viewModel.state.value.settings,
        )

        viewModel.togglePreferFfmpegDtsHd()
        assertEquals(
            seeded.copy(preferFfmpegTrueHd = true, preferFfmpegDts = true, preferFfmpegDtsHd = true),
            viewModel.state.value.settings,
        )
    }

    // ---- Troubleshooting (docs/21-user-reporting.md §6) --------------------

    @Test
    fun `toggling diagnostic logging persists the field and calls the recorder`() = runTest {
        val seeded = defaultTestSettings().copy(diagnosticLoggingEnabled = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val diagnostics = FakeDiagnosticsController()
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), diagnostics = diagnostics, ioDispatcher = Dispatchers.Main)

        viewModel.toggleDiagnosticLogging()

        assertEquals(seeded.copy(diagnosticLoggingEnabled = true), viewModel.state.value.settings)
        assertEquals(seeded.copy(diagnosticLoggingEnabled = true), gateway.setSettingsCalls.single())
        assertEquals(listOf(true), diagnostics.setDiagnosticLoggingCalls)
    }

    @Test
    fun `turning crash reports off discards a pending capture`() = runTest {
        val seeded = defaultTestSettings().copy(crashReportsEnabled = true)
        val gateway = FakeCoreGateway(settings = seeded)
        val diagnostics = FakeDiagnosticsController().apply { crashPendingValue = true }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), diagnostics = diagnostics, ioDispatcher = Dispatchers.Main)

        viewModel.toggleCrashReports()

        assertEquals(seeded.copy(crashReportsEnabled = false), viewModel.state.value.settings)
        assertEquals(listOf(false), diagnostics.setCrashReportsCalls)
        assertEquals(1, diagnostics.discardCrashCallCount)
        assertFalse(viewModel.state.value.crashPending)
    }

    @Test
    fun `turning crash reports on does not discard anything`() = runTest {
        val seeded = defaultTestSettings().copy(crashReportsEnabled = false)
        val gateway = FakeCoreGateway(settings = seeded)
        val diagnostics = FakeDiagnosticsController()
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), diagnostics = diagnostics, ioDispatcher = Dispatchers.Main)

        viewModel.toggleCrashReports()

        assertEquals(seeded.copy(crashReportsEnabled = true), viewModel.state.value.settings)
        assertEquals(0, diagnostics.discardCrashCallCount)
    }

    @Test
    fun `clearDiagnostics clears both the log and any crash capture`() = runTest {
        val gateway = FakeCoreGateway(settings = defaultTestSettings())
        val diagnostics = FakeDiagnosticsController().apply { crashPendingValue = true }
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), diagnostics = diagnostics, ioDispatcher = Dispatchers.Main)

        viewModel.clearDiagnostics()

        assertEquals(1, diagnostics.clearDiagnosticsCallCount)
        assertFalse(viewModel.state.value.crashPending)
    }

    @Test
    fun `a throwing diagnostics write does not skip the rest or the read`() {
        val ran = mutableListOf<String>()
        val queue = java.util.concurrent.ConcurrentLinkedQueue<() -> Unit>()
        queue.add { ran += "first"; error("boom") }
        queue.add { ran += "second" }
        drainDiagnosticsWrites(queue)
        assertEquals(listOf("first", "second"), ran)
        assertTrue(queue.isEmpty())
    }

    @Test
    fun `a failing clear still publishes the crash-pending read`() = runTest {
        val diagnostics = object : DiagnosticsController {
            override fun setDiagnosticLoggingEnabled(enabled: Boolean) = Unit
            override fun setCrashReportsEnabled(enabled: Boolean) = Unit
            override fun discardCrash() = Unit
            override fun clearDiagnostics() = error("disk")
            override fun crashPending(): Boolean = true
        }
        val gateway = FakeCoreGateway(settings = defaultTestSettings())
        val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, backgroundScope), diagnostics = diagnostics, ioDispatcher = Dispatchers.Main)

        viewModel.clearDiagnostics()

        assertTrue(viewModel.state.value.crashPending)
    }

    @Test
    fun `a slow earlier crash-pending read never overwrites a newer one`() {
        // Real threads: the first read blocks on a latch while the second runs to completion.
        val firstStarted = CountDownLatch(1)
        val releaseFirst = CountDownLatch(1)
        val reads = AtomicInteger(0)
        val diagnostics = object : DiagnosticsController {
            override fun setDiagnosticLoggingEnabled(enabled: Boolean) = Unit
            override fun setCrashReportsEnabled(enabled: Boolean) = Unit
            override fun discardCrash() = Unit
            override fun clearDiagnostics() = Unit
            override fun crashPending(): Boolean {
                if (reads.incrementAndGet() == 1) {
                    firstStarted.countDown()
                    assertTrue(releaseFirst.await(5, TimeUnit.SECONDS))
                    return true // the stale answer
                }
                return false // the newest answer
            }
        }
        // Counts finished io tasks; a task's completion includes the resumed (unconfined) Main
        // continuation, so "both done" means every possible publish has already happened.
        val tasksDone = CountDownLatch(2)
        val pool = Executors.newFixedThreadPool(2)
        val ioDispatcher = Executor { task -> pool.execute { task.run(); tasksDone.countDown() } }.asCoroutineDispatcher()
        val store = ViewModelStore()
        try {
            val gateway = FakeCoreGateway()
            val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, CoroutineScope(SupervisorJob())), diagnostics = diagnostics, ioDispatcher = ioDispatcher)
            store.put("settings", viewModel)
            assertTrue(firstStarted.await(5, TimeUnit.SECONDS))

            viewModel.clearDiagnostics() // second read, while the first is still blocked
            waitUntil { reads.get() == 2 && tasksDone.count == 1L }
            assertFalse(viewModel.state.value.crashPending)

            releaseFirst.countDown()
            assertTrue(tasksDone.await(5, TimeUnit.SECONDS))

            assertFalse(viewModel.state.value.crashPending)
        } finally {
            releaseFirst.countDown()
            store.clear()
            pool.shutdownNow()
        }
    }

    @Test
    fun `discarding and clearing run on the io dispatcher, ahead of the re-read`() {
        val ioThreadName = "diagnostics-io-test"
        val order = java.util.concurrent.CopyOnWriteArrayList<String>()
        val diagnostics = object : DiagnosticsController {
            override fun setDiagnosticLoggingEnabled(enabled: Boolean) = Unit
            override fun setCrashReportsEnabled(enabled: Boolean) = Unit
            override fun discardCrash() {
                order += "discard@${Thread.currentThread().name.substringBefore(' ')}"
            }
            override fun clearDiagnostics() {
                order += "clear@${Thread.currentThread().name.substringBefore(' ')}"
            }
            override fun crashPending(): Boolean {
                order += "read@${Thread.currentThread().name.substringBefore(' ')}"
                return false
            }
        }
        val pool = Executors.newSingleThreadExecutor { Thread(it, ioThreadName) }
        val store = ViewModelStore()
        try {
            val seeded = defaultTestSettings().copy(crashReportsEnabled = true)
            val gateway = FakeCoreGateway(settings = seeded)
            val viewModel = SettingsViewModel(gateway, SettingsStore(gateway, CoroutineScope(SupervisorJob())), diagnostics = diagnostics, ioDispatcher = pool.asCoroutineDispatcher())
            store.put("settings", viewModel)
            waitUntil { order.size == 1 }

            viewModel.toggleCrashReports()
            waitUntil { order.size == 3 }
            assertEquals(listOf("read", "discard", "read").map { "$it@$ioThreadName" }, order.toList())

            viewModel.clearDiagnostics()
            waitUntil { order.size == 5 }
            assertEquals(listOf("read", "discard", "read", "clear", "read").map { "$it@$ioThreadName" }, order.toList())
        } finally {
            store.clear()
            pool.shutdownNow()
        }
    }

    private fun waitUntil(condition: () -> Boolean) {
        val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(5)
        while (!condition()) {
            assertTrue("condition not met in time", System.nanoTime() < deadline)
            Thread.sleep(5)
        }
    }
}

/** [toggleHiddenLibrary] as a pure function, independent of the ViewModel wiring above. */
class SettingsPresetFunctionsTest {

    @Test
    fun `toggleHiddenLibrary adds an id that was not hidden`() {
        assertEquals(listOf("v1"), toggleHiddenLibrary(emptyList(), "v1"))
    }

    @Test
    fun `toggleHiddenLibrary removes an id that was already hidden`() {
        assertEquals(listOf("v2"), toggleHiddenLibrary(listOf("v1", "v2"), "v1"))
    }
}
