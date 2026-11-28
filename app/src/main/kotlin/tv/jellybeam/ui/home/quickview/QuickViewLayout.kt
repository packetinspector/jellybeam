package tv.jellybeam.ui.home.quickview

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.viewmodel.compose.viewModel
import tv.jellybeam.AppGraph
import tv.jellybeam.R
import tv.jellybeam.nav.Screen
import tv.jellybeam.nav.screenForView
import tv.jellybeam.ui.common.ActiveWhileTop
import tv.jellybeam.ui.home.HomeHostArgs
import tv.jellybeam.ui.home.HomeLayoutSpec
import tv.jellybeam.ui.nav.LocalDrawerOpenSink
import uniffi.jellybeam_core.ImageKind
import uniffi.jellybeam_core.NewKind
import uniffi.jellybeam_core.LibraryGridPrefs
import uniffi.jellybeam_core.QuickList
import uniffi.jellybeam_core.RuntimeBand
import uniffi.jellybeam_core.ViewSnapshot
import uniffi.jellybeam_core.quickviewListView

/** docs/32 §2: QuickView, as the host sees it; its view model lives in the Screen.QuickView entry's store. */
object QuickViewLayout : HomeLayoutSpec {
    @Composable
    override fun Screen(args: HomeHostArgs) {
        val viewModel: QuickViewViewModel = viewModel(
            factory = QuickViewViewModelFactory(AppGraph.gateway, AppGraph.strings, AppGraph.settingsStore),
        )
        ActiveWhileTop(args.isTop, viewModel::setActive)
        val state by viewModel.state.collectAsState()
        val drawerOpen = LocalDrawerOpenSink.current?.value == true
        val actions = remember(args.onNavigate, args.onOpenDetail, viewModel) {
            // docs/32 §1.9: a list opens in Library as a pseudo-view titled by the section that opened it.
            val listView = { list: QuickList, title: Int -> quickviewListView(list, AppGraph.strings.get(title)) }
            val openPage = { view: ViewSnapshot, preset: (LibraryGridPrefs) -> LibraryGridPrefs ->
                viewModel.openPage(view.id, preset) { args.onNavigate(Screen.Library(view)) }
            }
            val onList = { list: QuickList ->
                val view = listView(list, list.titleRes())
                if (list is QuickList.All) openPage(view, ::newestPrefs) else args.onNavigate(Screen.Library(view))
            }
            QuickViewActions(
                onSearch = { args.onNavigate(Screen.Search) },
                onShuffle = viewModel::openChooser,
                onShuffleBlurred = viewModel::shuffleBlurred,
                onPick = viewModel::pick,
                onCloseChooser = viewModel::closeChooser,
                onRandomEpisode = viewModel::randomEpisode,
                onPlay = viewModel::play,
                onOpenDetail = args.onOpenDetail,
                onList = onList,
                // docs/32 §1.7: Movie night is the All movies page under its own title.
                onMovieNight = { endsByMs ->
                    openPage(listView(QuickList.All(NewKind.MOVIES), R.string.quickview_chip_movie_night)) { prefs: LibraryGridPrefs -> movieNightPrefs(prefs, endsByMs) }
                },
                onLibrary = { args.onNavigate(screenForView(it.view)) },
            )
        }
        val imageUrl = remember {
            { itemId: String, kind: ImageKind, tag: String, width: UInt -> AppGraph.gateway.imageUrl(itemId, kind, tag, width) }
        }
        val chrome = state.feed.chrome
        QuickViewScreen(
            home = state.feed.content,
            loading = chrome.isLoading,
            chooser = state.chooser,
            showClock = chrome.showClock,
            resumeArt = chrome.resumeArt,
            isTop = args.isTop,
            backEnabled = args.isTop && !drawerOpen,
            imageUrl = imageUrl,
            actions = actions,
        )
    }
}

/** docs/32 §1.9: a list's title is the label of the section or chip that opens it. */
@StringRes
internal fun QuickList.titleRes(): Int = when (this) {
    is QuickList.All -> if (kind == NewKind.SHOWS) R.string.quickview_more_shows_title else R.string.quickview_more_movies_title
    is QuickList.Band -> when (band) {
        RuntimeBand.UNDER30 -> R.string.quickview_chip_under30
        RuntimeBand.ABOUT_AN_HOUR -> R.string.quickview_chip_hour
    }
}
