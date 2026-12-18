package tv.jellybeam.ui.discover

import android.annotation.SuppressLint
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.gestures.LocalBringIntoViewSpec
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.viewmodel.compose.viewModel
import coil.compose.AsyncImage
import tv.jellybeam.AppGraph
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.i18n.uppercaseUi
import tv.jellybeam.ui.cards.PlaceholderTile
import tv.jellybeam.ui.cards.focusRing
import tv.jellybeam.ui.cards.rememberHeaderPageBringIntoViewSpec
import tv.jellybeam.ui.cards.rememberShelfBringIntoViewSpec
import tv.jellybeam.ui.common.openTrailer
import tv.jellybeam.ui.focus.LocalFocusGate
import tv.jellybeam.ui.focus.FocusMemory
import tv.jellybeam.ui.focus.FocusRestorer
import tv.jellybeam.ui.focus.asFocusTarget
import tv.jellybeam.ui.focus.focusKey
import tv.jellybeam.ui.focus.placeByKeys
import tv.jellybeam.ui.focus.rememberFocusMemory
import tv.jellybeam.ui.focus.withPlacement
import tv.jellybeam.ui.music.BlocksAmbient
import tv.jellybeam.ui.nav.LocalDrawerFocusCoordinator
import tv.jellybeam.ui.focus.requestFocusUntilSuccess
import uniffi.jellybeam_core.SeerrAvailability
import uniffi.jellybeam_core.SeerrCard
import uniffi.jellybeam_core.SeerrMediaType
import uniffi.jellybeam_core.SeerrPersonRef
import uniffi.jellybeam_core.SeerrProfile
import uniffi.jellybeam_core.SeerrRootFolder
import uniffi.jellybeam_core.SeerrSeasonStatus
import uniffi.jellybeam_core.SeerrServiceServer

private val PAGE_MARGIN = 32.dp

/** Focus-key prefixes for this screen's shelves -- baked into the key itself
 * (`"shelf:<group>/card:<seerrCardKey>"`) so Similar and Recommended, which can share a title,
 * never collide in one [tv.jellybeam.ui.focus.FocusMemory]. */
private const val GROUP_SIMILAR = "similar"
private const val GROUP_RECOMMENDED = "recommended"

/** [SeerrAvailability]'s detail-line text (docs/14's availability-line rule), one string per
 * state. */
@Composable
private fun SeerrAvailability.detailLabel(): String = when (this) {
    SeerrAvailability.NOT_REQUESTED -> stringResource(R.string.discover_availability_not_requested)
    SeerrAvailability.PENDING -> stringResource(R.string.discover_availability_pending)
    SeerrAvailability.PROCESSING -> stringResource(R.string.discover_availability_processing)
    SeerrAvailability.PARTIALLY_AVAILABLE -> stringResource(R.string.discover_availability_partially_available)
    SeerrAvailability.AVAILABLE -> stringResource(R.string.discover_availability_available)
}

/** docs/15 §2: the one branch the detail page renders; the render `when` and [FocusRestorer] both read it. */
internal enum class DiscoverDetailPage { Loading, NotConfigured, Error, Content }

/** Render order: a known card outranks a refresh error; not-configured outranks both. */
internal fun discoverDetailPage(isLoading: Boolean, notConfigured: Boolean, hasError: Boolean, hasCard: Boolean): DiscoverDetailPage = when {
    isLoading -> DiscoverDetailPage.Loading
    notConfigured -> DiscoverDetailPage.NotConfigured
    hasCard -> DiscoverDetailPage.Content
    hasError -> DiscoverDetailPage.Error
    else -> DiscoverDetailPage.Loading
}

/** §2 rule 3's declared target per page, always one that page renders; none while nothing focusable is drawn. */
internal enum class DiscoverDetailFallback { None, Retry, Actions }

internal fun discoverDetailFallback(page: DiscoverDetailPage): DiscoverDetailFallback = when (page) {
    DiscoverDetailPage.Loading, DiscoverDetailPage.NotConfigured -> DiscoverDetailFallback.None
    DiscoverDetailPage.Error -> DiscoverDetailFallback.Retry
    DiscoverDetailPage.Content -> DiscoverDetailFallback.Actions
}

/** docs/15 §4: the page places focus (dialog seeds, invoker return, dialog Back) only while top with its drawer closed. */
internal fun discoverPageOwnsFocus(isTop: Boolean, drawerOpen: Boolean): Boolean = isTop && !drawerOpen

/** An in-place drawer close with a dialog open hands focus to the dialog, not the drawer's content restore. */
internal fun drawerCloseHandledByDialog(navigatingAway: Boolean, dialogOpen: Boolean): Boolean = !navigatingAway && dialogOpen

/** One action-row pill's identity + behavior, built once per composition so the row and the
 * becoming-top restore effect agree on the same [id]/order. */
private data class ActionSpec(
    val id: String,
    val label: String,
    val onClick: () -> Unit,
    val actionable: Boolean = true,
    val primary: Boolean = false,
)

/**
 * A Seerr title's detail page (docs/14-seerr-discover.md UI section): backdrop, title/meta/scores,
 * overview, availability line, action row, TV season list + request dialog, and
 * Cast/Similar/Recommended shelves.
 *
 * docs/15-focus-and-selection.md §2-§5: [tv.jellybeam.ui.focus.FocusMemory] keys every focusable
 * directly (`"action:<id>"`, `"person:<id>"`, `"shelf:similar/card:<key>"`,
 * `"shelf:recommended/card:<key>"`, group baked in since Similar/Recommended can share a title).
 * No §2 rule-2 selected item, so `selectedKey` stays `null`. [FocusRestorer]'s `ready` gates on
 * `!state.isLoading && state.card != null`.
 *
 * §4: [RequestOptionsDialog]/[ConfirmDialog] are overlay `Box`es in the same retained layer, not
 * a Compose `Dialog`, so opening one doesn't flip `isTop`; the invoking pill records its own key as
 * the invoker and focus returns to it (or its replacement) via [FocusMemory.placeByKeys] on close.
 */
@Composable
fun DiscoverDetailScreen(
    mediaType: SeerrMediaType,
    tmdbId: Long,
    onOpenDetail: (mediaType: SeerrMediaType, tmdbId: Long) -> Unit,
    onOpenPerson: (personId: Long) -> Unit,
    /** [tv.jellybeam.MainActivity]'s `openDiscoverLibraryItem` -- resolves and pushes the native
     * Jellyfin Detail page; fails open if resolution fails. */
    onGoToLibrary: (itemId: String) -> Unit,
    isTop: Boolean = true,
    viewModel: DiscoverDetailViewModel = viewModel(
        factory = DiscoverDetailViewModelFactory(AppGraph.gateway, AppGraph.strings, mediaType, tmdbId),
    ),
) {
    val focusGate = LocalFocusGate.current
    val state by viewModel.state.collectAsState()
    val context = LocalContext.current
    val firstActionRequester = remember { FocusRequester() }

    val memory = rememberFocusMemory(mediaType, tmdbId)
    val castListState = remember { LazyListState() }
    val similarListState = remember { LazyListState() }
    val recommendedListState = remember { LazyListState() }

    // §5: scroll a not-yet-composed cast/shelf member into view by key before FocusRestorer
    // retries. Action pills are never virtualized, so a miss on "action:" is genuine.
    memory.scrollTo = scrollTo@{ key ->
        when {
            key.startsWith("person:") -> {
                val id = key.removePrefix("person:")
                val index = state.cast.indexOfFirst { it.personId.toString() == id }
                if (index < 0) return@scrollTo false
                castListState.scrollToItem(index)
                true
            }
            key.startsWith("shelf:$GROUP_SIMILAR/card:") -> {
                val cardKey = key.removePrefix("shelf:$GROUP_SIMILAR/card:")
                val index = state.similar.indexOfFirst { seerrCardKey(it.mediaType, it.tmdbId) == cardKey }
                if (index < 0) return@scrollTo false
                similarListState.scrollToItem(index)
                true
            }
            key.startsWith("shelf:$GROUP_RECOMMENDED/card:") -> {
                val cardKey = key.removePrefix("shelf:$GROUP_RECOMMENDED/card:")
                val index = state.recommendations.indexOfFirst { seerrCardKey(it.mediaType, it.tmdbId) == cardKey }
                if (index < 0) return@scrollTo false
                recommendedListState.scrollToItem(index)
                true
            }
            else -> false
        }
    }

    // §2 rule 3 per [DiscoverDetailPage]: a stale key whose cast/shelf group still has members
    // restores to that group's nearest visible member, else the first action pill; an error page
    // seeds its Retry; a not-configured page draws nothing focusable, so it declares none. A Retry
    // is a fresh landing ([reloadKey]), so a page that comes back lands on its first action.
    val errorRetryRequester = remember { FocusRequester() }
    val page = discoverDetailPage(state.isLoading, state.notConfigured, state.error != null, state.card != null)
    val dialogOpen = state.requestDialogVisible || state.cancelDialogVisible
    // One seed for whichever dialog is open: the dialog owns placement while it is up (docs/15 §4).
    val dialogSeedRequester = remember { FocusRequester() }
    FocusRestorer(
        memory = memory,
        isTop = isTop,
        ready = page != DiscoverDetailPage.Loading,
        reloadKey = state.loadGeneration,
        modal = { if (dialogOpen) dialogSeedRequester.asFocusTarget() else null },
        fallback = {
            when (discoverDetailFallback(page)) {
                DiscoverDetailFallback.None -> return@FocusRestorer null
                DiscoverDetailFallback.Retry -> return@FocusRestorer errorRetryRequester.asFocusTarget()
                DiscoverDetailFallback.Actions -> Unit
            }
            val staleKey = memory.lastKey
            val nearby = when {
                staleKey?.startsWith("person:") == true && state.cast.isNotEmpty() -> {
                    val index = castListState.firstVisibleItemIndex.coerceIn(0, state.cast.lastIndex)
                    memory.target("person:${state.cast[index].personId}")
                }
                staleKey?.startsWith("shelf:$GROUP_SIMILAR/card:") == true && state.similar.isNotEmpty() -> {
                    val index = similarListState.firstVisibleItemIndex.coerceIn(0, state.similar.lastIndex)
                    val card = state.similar[index]
                    memory.target("shelf:$GROUP_SIMILAR/card:${seerrCardKey(card.mediaType, card.tmdbId)}")
                }
                staleKey?.startsWith("shelf:$GROUP_RECOMMENDED/card:") == true && state.recommendations.isNotEmpty() -> {
                    val index = recommendedListState.firstVisibleItemIndex.coerceIn(0, state.recommendations.lastIndex)
                    val card = state.recommendations[index]
                    memory.target("shelf:$GROUP_RECOMMENDED/card:${seerrCardKey(card.mediaType, card.tmdbId)}")
                }
                else -> null
            }
            nearby ?: firstActionRequester.asFocusTarget()
        },
        tag = "discover-detail",
    )

    // docs/15 §4: an open drawer holds focus inside this layer, so the page's own placements (a
    // dialog's seed, the invoker return) wait for it; an in-place close with a dialog open hands
    // focus to the dialog's seed instead of the drawer's generic content restore.
    var drawerOpen by remember { mutableStateOf(false) }
    val latestDialogOpen by rememberUpdatedState(dialogOpen)
    val drawerFocusCoordinator = LocalDrawerFocusCoordinator.current
    if (drawerFocusCoordinator != null) {
        SideEffect {
            drawerFocusCoordinator.onDrawerOpened = { drawerOpen = true }
            drawerFocusCoordinator.onDrawerClosed = { navigatingAway ->
                drawerOpen = false
                drawerCloseHandledByDialog(navigatingAway, latestDialogOpen)
            }
        }
    }
    val ownsFocus = discoverPageOwnsFocus(isTop, drawerOpen)

    // §4: a busy pill keeps its focus, so this only re-places focus that a closed dialog or a vanished
    // pill took with it: on the invoker, else the pill that replaced it ([actionFocusKeys]).
    val actionKeys = state.actionKeys()
    var pageHasFocus by remember { mutableStateOf(false) }
    LaunchedEffect(ownsFocus, dialogOpen, state.busy, actionKeys) {
        val invoker = memory.invokerKey
        if (!ownsFocus || dialogOpen || state.busy || invoker == null) return@LaunchedEffect
        // One frame so a detached node's focus loss has reached [pageHasFocus].
        withFrameNanos { }
        memory.withPlacement { memory.placeByKeys(actionFocusKeys(invoker, actionKeys, pageHasFocus), focusGate) }
        memory.invokerKey = null
    }

    LaunchedEffect(state.transientEvent) {
        val event = state.transientEvent ?: return@LaunchedEffect
        val messageRes = when (event) {
            DiscoverDetailTransientEvent.REQUEST_SUBMITTED -> R.string.discover_request_submitted
            DiscoverDetailTransientEvent.REQUEST_CANCELLED -> R.string.discover_request_cancelled
        }
        Toast.makeText(context, messageRes, Toast.LENGTH_SHORT).show()
        viewModel.dismissTransientEvent()
    }

    Box(modifier = Modifier.fillMaxSize().background(JellybeamTheme.Notte).onFocusChanged { pageHasFocus = it.hasFocus }) {
        when (page) {
            DiscoverDetailPage.Loading -> Unit // blank Notte, same "between-screens" convention as SettingsScreen
            DiscoverDetailPage.NotConfigured -> DiscoverMessage(stringResource(R.string.discover_not_configured))
            DiscoverDetailPage.Error -> DiscoverErrorMessage(state.error.orEmpty(), onRetry = viewModel::retry, retryFocusRequester = errorRetryRequester)
            DiscoverDetailPage.Content -> DiscoverDetailContent(
                state = state,
                viewModel = viewModel,
                onOpenDetail = onOpenDetail,
                onOpenPerson = onOpenPerson,
                onGoToLibrary = onGoToLibrary,
                firstActionRequester = firstActionRequester,
                memory = memory,
                castListState = castListState,
                similarListState = similarListState,
                recommendedListState = recommendedListState,
            )
        }

        if (state.requestDialogVisible) {
            RequestOptionsDialog(state = state, viewModel = viewModel, ownsFocus = ownsFocus, firstFocusRequester = dialogSeedRequester)
        }
        if (state.cancelDialogVisible) {
            ConfirmDialog(
                ownsFocus = ownsFocus,
                dismissRequester = dialogSeedRequester,
                title = stringResource(R.string.discover_cancel_request_title),
                body = stringResource(R.string.discover_cancel_request_body),
                confirmLabel = stringResource(if (state.busy) R.string.discover_cancelling else R.string.discover_cancel_request_confirm),
                dismissLabel = stringResource(R.string.discover_cancel_request_dismiss),
                busy = state.busy,
                onConfirm = viewModel::confirmCancel,
                onDismiss = viewModel::dismissCancelDialog,
            )
        }
    }
}

@OptIn(androidx.compose.foundation.ExperimentalFoundationApi::class)
@Composable
private fun DiscoverDetailContent(
    state: DiscoverDetailUiState,
    viewModel: DiscoverDetailViewModel,
    onOpenDetail: (SeerrMediaType, Long) -> Unit,
    onOpenPerson: (Long) -> Unit,
    onGoToLibrary: (String) -> Unit,
    firstActionRequester: FocusRequester,
    memory: FocusMemory,
    castListState: LazyListState,
    similarListState: LazyListState,
    recommendedListState: LazyListState,
) {
    val card = state.card ?: return
    val context = LocalContext.current
    val accent = LocalAccent.current

    // Provided at the scrolling container itself; see [rememberHeaderPageBringIntoViewSpec].
    val pageScrollState = rememberScrollState()
    var headerBottomPx by remember { mutableFloatStateOf(Float.NaN) }
    @OptIn(androidx.compose.foundation.ExperimentalFoundationApi::class)
    CompositionLocalProvider(
        androidx.compose.foundation.gestures.LocalBringIntoViewSpec provides
            rememberHeaderPageBringIntoViewSpec(pageScrollState) { headerBottomPx },
    ) {
    Column(modifier = Modifier.fillMaxSize().verticalScroll(pageScrollState)) {
        // Backdrop sits behind content, not in a section above it: `matchParentSize()` fills
        // whatever height the foreground content needs so the hero fits the first viewport;
        // `heightIn(min = ...)` keeps short content from collapsing to a thin strip.
        Box(modifier = Modifier.fillMaxWidth().heightIn(min = 280.dp)) {
            if (card.backdropUrl != null) {
                AsyncImage(
                    model = card.backdropUrl,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.matchParentSize(),
                )
            } else {
                PlaceholderTile(name = card.title, modifier = Modifier.matchParentSize())
            }
            Box(
                modifier = Modifier
                    .matchParentSize()
                    .background(Brush.verticalGradient(listOf(Color.Transparent, JellybeamTheme.Notte))),
            )

            Column(
                modifier = Modifier.padding(horizontal = PAGE_MARGIN, vertical = 20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                BasicText(
                    text = card.title,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    style = TextStyle(
                        fontFamily = JellybeamTheme.Archivo,
                        fontWeight = FontWeight.Bold,
                        color = JellybeamTheme.Panna,
                        fontSize = 30.sp,
                        lineHeight = 34.sp,
                    ),
                )

                val metaLine = buildList {
                    card.year?.let { add(it.toString()) }
                    displayRuntimeMinutes(state.runtimeMinutes)?.let { add(stringResource(R.string.discover_runtime_minutes, it)) }
                    if (state.genres.isNotEmpty()) add(state.genres.joinToString(", ") { it.name })
                }.joinToString("  ·  ")
                if (metaLine.isNotEmpty()) {
                    BasicText(text = metaLine, style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna2, fontSize = 14.sp))
                }

                if (state.criticsScore != null || state.audienceScore != null) {
                    val scoreLine = listOfNotNull(
                        state.criticsScore?.let { stringResource(R.string.discover_score_critics, it) },
                        state.audienceScore?.let { stringResource(R.string.discover_score_audience, it) },
                    ).joinToString("  ·  ")
                    BasicText(text = scoreLine, style = TextStyle(fontFamily = JellybeamTheme.MartianMono, color = JellybeamTheme.Grigio, fontSize = 12.sp))
                }

                BasicText(
                    text = card.availability.detailLabel(),
                    style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.SemiBold, color = accent.accentInk, fontSize = 14.sp),
                )

                card.overview?.let { overview ->
                    BasicText(
                        text = overview,
                        maxLines = 6,
                        overflow = TextOverflow.Ellipsis,
                        style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna2, fontSize = 15.sp, lineHeight = 20.sp),
                    )
                }

                val actions = state.actionSlots().map { slot ->
                    when (slot.id) {
                        ACTION_GO_TO_LIBRARY -> ActionSpec(
                            id = slot.id,
                            label = stringResource(R.string.discover_action_go_to_library),
                            onClick = { onGoToLibrary(card.jellyfinItemId!!) },
                            primary = slot.primary,
                        )
                        ACTION_CANCEL_REQUEST -> ActionSpec(
                            id = slot.id,
                            label = stringResource(R.string.discover_action_cancel_request),
                            // §4: the invoker is the pill itself, not lastKey, which a seeded focus never wrote.
                            onClick = { memory.invokerKey = "action:${slot.id}"; viewModel.openCancelDialog() },
                            actionable = slot.actionable,
                        )
                        ACTION_REQUEST -> ActionSpec(
                            id = slot.id,
                            label = stringResource(R.string.discover_action_request),
                            onClick = { memory.invokerKey = "action:${slot.id}"; viewModel.startRequest(false) },
                            actionable = slot.actionable,
                            primary = slot.primary,
                        )
                        ACTION_REQUEST_4K -> ActionSpec(
                            id = slot.id,
                            label = stringResource(R.string.discover_action_request_4k),
                            onClick = { memory.invokerKey = "action:${slot.id}"; viewModel.startRequest(true) },
                            actionable = slot.actionable,
                        )
                        ACTION_WATCHLIST -> ActionSpec(
                            id = slot.id,
                            label = stringResource(watchlistActionLabel(state.onWatchlist == true)),
                            onClick = viewModel::toggleWatchlist,
                            actionable = slot.actionable,
                        )
                        else -> ActionSpec(
                            id = slot.id,
                            label = stringResource(R.string.discover_action_trailer),
                            onClick = {
                                if (!openTrailer(context, state.trailerUrl!!)) {
                                    Toast.makeText(context, R.string.trailer_unavailable, Toast.LENGTH_SHORT).show()
                                }
                            },
                        )
                    }
                }

                Row(
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    // The action row closes the header for [rememberHeaderPageBringIntoViewSpec].
                    modifier = Modifier.onGloballyPositioned { headerBottomPx = it.boundsInRoot().bottom + pageScrollState.value },
                ) {
                    actions.forEachIndexed { index, action ->
                        // docs/15 §4: one node per slot, so Request turning into Cancel request keeps its focus.
                        key(index) {
                            var pillModifier: Modifier = Modifier.focusKey(memory, "action:${action.id}")
                            // First-open seed only (§2 rule 3's fallback); FocusRestorer owns every
                            // later restore.
                            if (index == 0) pillModifier = pillModifier.focusRequester(firstActionRequester)
                            ActionPill(
                                label = action.label,
                                onClick = action.onClick,
                                inert = !action.actionable,
                                primary = action.primary,
                                modifier = pillModifier,
                            )
                        }
                    }
                }
                (state.requestError ?: state.cancelError ?: state.watchlistError ?: state.error)?.let { error ->
                    BasicText(text = error, style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna, fontSize = 13.sp))
                }
            }
        }

        // Vertical inset only: each shelf pads its own header and row so the rows run to the
        // screen edge and scroll like Discover's browse rows, instead of clipping at the margin.
        Column(
            modifier = Modifier.padding(vertical = 20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (state.seasons.isNotEmpty()) {
                SeasonList(state.seasons, modifier = Modifier.padding(horizontal = PAGE_MARGIN))
            }

            if (state.cast.isNotEmpty()) {
                PersonRefShelf(
                    title = stringResource(R.string.discover_cast_row_title),
                    people = state.cast,
                    listState = castListState,
                    onOpenPerson = onOpenPerson,
                    memory = memory,
                )
            }
            if (state.similar.isNotEmpty()) {
                CardShelf(
                    title = stringResource(R.string.discover_similar_row_title),
                    cards = state.similar,
                    listState = similarListState,
                    onOpenDetail = onOpenDetail,
                    keyPrefix = "shelf:$GROUP_SIMILAR/card:",
                    memory = memory,
                )
            }
            if (state.recommendations.isNotEmpty()) {
                CardShelf(
                    title = stringResource(R.string.discover_recommended_row_title),
                    cards = state.recommendations,
                    listState = recommendedListState,
                    onOpenDetail = onOpenDetail,
                    keyPrefix = "shelf:$GROUP_RECOMMENDED/card:",
                    memory = memory,
                )
            }
        }
    }
    }
}

/** Informational-only season list (availability per season); the *pickable* checkbox list lives
 * in [RequestOptionsDialog]. */
@Composable
private fun SeasonList(seasons: List<SeerrSeasonStatus>, modifier: Modifier = Modifier) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        seasons.forEach { season ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                BasicText(text = season.name ?: stringResource(R.string.detail_menu_kicker_season, season.seasonNumber), style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna2, fontSize = 14.sp))
                BasicText(text = season.availability.detailLabel(), style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 13.sp))
            }
        }
    }
}

/** Shelf header at the page margin, matching the row's unscrolled content padding. */
@Composable
private fun ShelfTitle(title: String) {
    BasicText(
        text = title,
        modifier = Modifier.padding(horizontal = PAGE_MARGIN),
        style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.Bold, color = JellybeamTheme.Panna, fontSize = 16.sp),
    )
}

/** Full-bleed shelf row: the margin is content padding, not a layout inset, so cards scroll to
 * the screen edge; the focused card pins at [PAGE_MARGIN] like Home's and Discover's rows. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun ShelfRow(listState: LazyListState, content: LazyListScope.() -> Unit) {
    CompositionLocalProvider(LocalBringIntoViewSpec provides rememberShelfBringIntoViewSpec(startMargin = PAGE_MARGIN)) {
        LazyRow(
            state = listState,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            contentPadding = PaddingValues(horizontal = PAGE_MARGIN),
            content = content,
        )
    }
}

@Composable
private fun PersonRefShelf(
    title: String,
    people: List<SeerrPersonRef>,
    listState: LazyListState,
    onOpenPerson: (Long) -> Unit,
    memory: FocusMemory,
) {
    val accent = LocalAccent.current
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ShelfTitle(title)
        ShelfRow(listState) {
            itemsIndexed(people, key = { _, person -> person.personId }) { _, person ->
                val personKey = remember(person.personId) { person.personId.toString() }
                var isFocused by remember { mutableStateOf(false) }
                Column(
                    modifier = Modifier
                        .width(80.dp)
                        .focusKey(memory, "person:$personKey")
                        .onFocusChanged { isFocused = it.isFocused }
                        .clickable { onOpenPerson(person.personId) },
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Box(modifier = Modifier.size(72.dp).focusRing(isFocused = isFocused, cornerRadius = 36.dp, color = accent.accentInk).clip(CircleShape).background(JellybeamTheme.SurfaceRaised)) {
                        if (person.profileUrl != null) {
                            AsyncImage(
                                model = person.profileUrl,
                                contentDescription = null,
                                contentScale = ContentScale.Crop,
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                    }
                    BasicText(
                        text = person.name,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna2, fontSize = 12.sp),
                    )
                    person.role?.let {
                        BasicText(
                            text = it,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 11.sp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun CardShelf(
    title: String,
    cards: List<SeerrCard>,
    listState: LazyListState,
    onOpenDetail: (SeerrMediaType, Long) -> Unit,
    /** `"shelf:similar/card:"` or `"shelf:recommended/card:"` -- see [DiscoverDetailScreen] doc
     * for why the group is baked into the key. */
    keyPrefix: String,
    memory: FocusMemory,
) {
    var focusedIndex by remember(title) { mutableStateOf<Int?>(null) }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ShelfTitle(title)
        ShelfRow(listState) {
            itemsIndexed(cards, key = { _, card -> seerrCardKey(card.mediaType, card.tmdbId) }) { index, card ->
                val cardKey = remember(card.mediaType, card.tmdbId) { seerrCardKey(card.mediaType, card.tmdbId) }
                val isFocused by remember(index) { derivedStateOf { focusedIndex == index } }
                SeerrPosterCard(
                    posterUrl = card.posterUrl,
                    title = card.title,
                    year = card.year,
                    availability = card.availability,
                    isFocused = isFocused,
                    onClick = { onOpenDetail(card.mediaType, card.tmdbId) },
                    modifier = Modifier
                        .focusKey(memory, "$keyPrefix$cardKey")
                        .onFocusChanged { focusState ->
                            if (focusState.isFocused) {
                                focusedIndex = index
                            } else if (focusedIndex == index) {
                                focusedIndex = null
                            }
                        },
                )
            }
        }
    }
}

/** House pill-button recipe (fill-on-focus vocabulary shared with
 * [tv.jellybeam.ui.signin.SignInScreen]'s `SignInButton`/settings chips); `primary` spends the one
 * accent-bordered action per row when idle. `enabled = false` takes the pill out of focus;
 * `inert` keeps it focusable but ignores Select, so a busy state never strands focus (docs/15 §4). */
@Composable
private fun ActionPill(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    inert: Boolean = false,
    primary: Boolean = false,
    selected: Boolean = false,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val isFocused by interactionSource.collectIsFocusedAsState()
    val accent = LocalAccent.current
    // One accent per meaning: focused pill is the only fill, `primary` is the only accent border,
    // `selected` is accent text on the ordinary hairline chip.
    val background = when {
        !isFocused -> Color.Transparent
        inert -> accent.accent.copy(alpha = 0.5f)
        else -> accent.accent
    }
    val textColor = when {
        isFocused -> accent.onAccent
        inert -> JellybeamTheme.Grigio
        selected -> accent.accentInk
        else -> JellybeamTheme.Panna
    }

    Box(
        modifier = modifier
            .background(background, RoundedCornerShape(50))
            .then(if (!isFocused) Modifier.border(1.dp, if (primary) accent.accentInk else JellybeamTheme.Hairline, RoundedCornerShape(50)) else Modifier)
            .clickable(interactionSource = interactionSource, indication = null, enabled = enabled, onClick = { if (!inert) onClick() })
            .padding(horizontal = 18.dp, vertical = 10.dp),
    ) {
        // Every pill label is a single line, ellipsized, never letter-wrapped.
        BasicText(
            text = label,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.SemiBold, color = textColor, fontSize = 14.sp),
        )
    }
}

/**
 * [tv.jellybeam.ui.server.ServerManagementScreen]'s `RemoveConfirmation` recipe generalized for any
 * Yes/No confirmation. [dismissRequester] seeds focus on the dismiss action; the outer [Box]'s
 * `focusProperties { exit }` traps D-pad focus inside the overlay; [BackHandler] intercepts Back
 * first via LIFO dispatcher registration.
 */
@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
@Composable
private fun ConfirmDialog(
    ownsFocus: Boolean,
    dismissRequester: FocusRequester,
    title: String,
    body: String,
    confirmLabel: String,
    dismissLabel: String,
    busy: Boolean,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    BlocksAmbient()
    // Seeds only while its page owns focus (top, drawer closed); the page's FocusRestorer places
    // this seed itself when the layer becomes top again (docs/15 §4).
    val focusGate = LocalFocusGate.current
    LaunchedEffect(ownsFocus) { if (ownsFocus) requestFocusUntilSuccess(focusGate) { dismissRequester.requestFocus() } }
    // An open drawer owns Back inside this layer; its handler registered first, so this one yields.
    BackHandler(enabled = ownsFocus, onBack = onDismiss)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(JellybeamTheme.Notte.copy(alpha = 0.85f))
            .focusProperties { exit = { FocusRequester.Cancel } }
            .focusGroup(),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier.width(560.dp).background(JellybeamTheme.Surface, RoundedCornerShape(12.dp)).padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            BasicText(text = title, style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.Bold, color = JellybeamTheme.Panna, fontSize = 22.sp))
            BasicText(text = body, style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 14.sp))
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                ActionPill(label = dismissLabel, onClick = onDismiss, inert = busy, modifier = Modifier.focusRequester(dismissRequester))
                ActionPill(label = confirmLabel, onClick = onConfirm, inert = busy, primary = true)
            }
        }
    }
}

/**
 * The season checkbox list (TV only) plus profile/root-folder pickers, shown only when
 * [DiscoverDetailUiState.requestOptions] has a server to pick from. A TV title can reach this
 * dialog with `requestOptions == null` since seasons must always be picked, so [options] is
 * nullable and every server/profile/folder block is skipped rather than treated as an error. A
 * non-requestable season renders checked and inert; select-all only affects requestable seasons;
 * submit is disabled until one requestable season is selected.
 *
 * [firstFocusRequester] seeds focus in priority order: first requestable season row, else first
 * rendered picker chip, else Cancel -- never a disabled control, since `requestFocus()` fails
 * forever on those. [seedFocusIfFirst] claims the shared requester for the first eligible
 * candidate. Same exit-trap and Back-dismisses-dialog handling as [ConfirmDialog].
 */
@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
@Composable
private fun RequestOptionsDialog(
    state: DiscoverDetailUiState,
    viewModel: DiscoverDetailViewModel,
    ownsFocus: Boolean,
    firstFocusRequester: FocusRequester,
) {
    BlocksAmbient()
    val options = state.requestOptions
    val isTv = state.seasons.isNotEmpty()
    // A missing season pick takes Submit out of focus; a busy state only makes it inert (docs/15 §4).
    val submitEnabled = !isTv || canSubmitSeasonRequest(state.seasons, state.seasonSelection)

    // Gated on ownership for the same reason as ConfirmDialog's seed.
    val focusGate = LocalFocusGate.current
    LaunchedEffect(ownsFocus) { if (ownsFocus) requestFocusUntilSuccess(focusGate) { firstFocusRequester.requestFocus() } }
    BackHandler(enabled = ownsFocus, onBack = viewModel::dismissRequestDialog)

    // Fresh every recomposition -- exactly one candidate claims [firstFocusRequester] per pass,
    // whichever eligible element appears first in layout order.
    var firstFocusAssigned = false
    fun Modifier.seedFocusIfFirst(): Modifier {
        if (firstFocusAssigned) return this
        firstFocusAssigned = true
        return this.focusRequester(firstFocusRequester)
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(JellybeamTheme.Notte.copy(alpha = 0.85f))
            .focusProperties { exit = { FocusRequester.Cancel } }
            .focusGroup(),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier
                .width(640.dp)
                // A long season list scrolls inside a capped panel height instead of stretching
                // the dialog off screen; the FlowRow wrap below means a short dialog reserves no
                // unused space.
                .heightIn(max = 520.dp)
                .background(JellybeamTheme.Surface, RoundedCornerShape(12.dp))
                .padding(24.dp)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            BasicText(text = stringResource(R.string.discover_request_dialog_title), style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.Bold, color = JellybeamTheme.Panna, fontSize = 22.sp))

            if (isTv) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DialogKicker(stringResource(R.string.discover_request_dialog_seasons))
                        ActionPill(label = stringResource(R.string.discover_request_dialog_select_all), onClick = viewModel::toggleSelectAllSeasons)
                    }
                    state.seasons.forEach { season ->
                        val checked = !season.requestable || state.seasonSelection[season.seasonNumber] == true
                        // docs/07 §4: the row's own ring is its only focus cue (the app provides no indication).
                        var rowFocused by remember(season.seasonNumber) { mutableStateOf(false) }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .let { if (season.requestable) it.seedFocusIfFirst() else it }
                                .onFocusChanged { rowFocused = it.isFocused }
                                .focusRing(rowFocused, cornerRadius = 6.dp, color = LocalAccent.current.accentInk)
                                .clickable(enabled = season.requestable) { viewModel.toggleSeason(season) }
                                .padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            SeasonCheckbox(checked = checked, inert = !season.requestable)
                            BasicText(
                                text = season.name ?: stringResource(R.string.detail_menu_kicker_season, season.seasonNumber),
                                modifier = Modifier,
                                style = TextStyle(
                                    fontFamily = JellybeamTheme.Archivo,
                                    color = if (season.requestable) JellybeamTheme.Panna else JellybeamTheme.Grigio,
                                    fontSize = 14.sp,
                                ),
                            )
                        }
                    }
                }
            }

            if (options != null && options.servers.size > 1) {
                PickerRow(
                    label = stringResource(R.string.discover_request_dialog_server),
                    options = options.servers,
                    selectedId = state.selectedServerId,
                    idOf = SeerrServiceServer::serverId,
                    nameOf = SeerrServiceServer::name,
                    firstChipModifier = Modifier.seedFocusIfFirst(),
                    onSelect = { viewModel.selectServer(it) },
                )
            }
            val activeServer = options?.servers?.firstOrNull { it.serverId == state.selectedServerId } ?: options?.servers?.firstOrNull()
            activeServer?.let { server ->
                if (server.profiles.size > 1) {
                    PickerRow(
                        label = stringResource(R.string.discover_request_dialog_profile),
                        options = server.profiles,
                        selectedId = state.selectedProfileId,
                        idOf = SeerrProfile::id,
                        nameOf = SeerrProfile::name,
                        firstChipModifier = Modifier.seedFocusIfFirst(),
                        onSelect = { viewModel.selectProfile(it) },
                    )
                }
                if (server.rootFolders.size > 1) {
                    PickerRow(
                        label = stringResource(R.string.discover_request_dialog_folder),
                        options = server.rootFolders,
                        selectedId = null,
                        idOf = { 0L },
                        nameOf = SeerrRootFolder::path,
                        selectedName = state.selectedRootFolder,
                        firstChipModifier = Modifier.seedFocusIfFirst(),
                        onSelectByName = { viewModel.selectRootFolder(it) },
                    )
                }
            }

            state.requestError?.let { error ->
                BasicText(text = error, style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna, fontSize = 13.sp))
            }

            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                ActionPill(
                    label = stringResource(R.string.discover_request_dialog_cancel),
                    onClick = viewModel::dismissRequestDialog,
                    inert = state.busy,
                    modifier = Modifier.seedFocusIfFirst(),
                )
                ActionPill(
                    label = stringResource(R.string.discover_request_dialog_submit),
                    onClick = viewModel::confirmRequestDialog,
                    enabled = submitEnabled,
                    inert = state.busy,
                    primary = true,
                )
            }
        }
    }
}

/** The dialog's section labels share the sheets' own kicker voice (mono, small, muted, uppercase)
 * instead of a bold body line -- the label should whisper, the chips speak. */
@Composable
private fun DialogKicker(text: String) {
    BasicText(
        text = text.uppercaseUi(),
        style = TextStyle(fontFamily = JellybeamTheme.MartianMono, color = JellybeamTheme.Grigio, fontSize = 11.sp),
    )
}

@Composable
private fun SeasonCheckbox(checked: Boolean, inert: Boolean) {
    val accent = LocalAccent.current
    Box(
        modifier = Modifier
            .size(20.dp)
            .background(if (checked) accent.accent else Color.Transparent, RoundedCornerShape(4.dp))
            .border(1.dp, if (checked) accent.accent else JellybeamTheme.Hairline, RoundedCornerShape(4.dp)),
        contentAlignment = Alignment.Center,
    ) {
        if (checked) {
            BasicText(
                text = "✓",
                style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.Bold, color = if (inert && !accent.deep) JellybeamTheme.Grigio else accent.onAccent, fontSize = 12.sp),
            )
        }
    }
}

/**
 * A chip picker (server/profile), `id`-keyed. [FlowRow] wraps onto as many lines as needed rather
 * than overflowing the panel width. [firstChipModifier] applies to the selected chip (chip 0 if
 * none selected) -- see [RequestOptionsDialog]'s `seedFocusIfFirst`.
 */
// firstChipModifier targets the seeded chip, not the row root; ModifierParameter doesn't apply.
@SuppressLint("ModifierParameter")
@Composable
private fun <T> PickerRow(
    label: String,
    options: List<T>,
    selectedId: Long?,
    idOf: (T) -> Long,
    nameOf: (T) -> String,
    firstChipModifier: Modifier = Modifier,
    onSelect: (Long) -> Unit,
) {
    // Seeds the selected chip, falling back to chip 0 when nothing is selected.
    val seedIndex = options.indexOfFirst { idOf(it) == selectedId }.coerceAtLeast(0)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        DialogKicker(label)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            options.forEachIndexed { index, option ->
                ActionPill(
                    label = nameOf(option),
                    onClick = { onSelect(idOf(option)) },
                    selected = idOf(option) == selectedId,
                    modifier = if (index == seedIndex) firstChipModifier else Modifier,
                )
            }
        }
    }
}

/** [PickerRow]'s name-keyed overload -- [SeerrRootFolder] has no server-issued numeric id, only
 * a path. Same [FlowRow]/[firstChipModifier] treatment as the other overload. */
// firstChipModifier targets the seeded chip, not the row root; ModifierParameter doesn't apply.
@SuppressLint("ModifierParameter")
@Composable
private fun <T> PickerRow(
    label: String,
    options: List<T>,
    selectedId: Long?,
    idOf: (T) -> Long,
    nameOf: (T) -> String,
    selectedName: String?,
    firstChipModifier: Modifier = Modifier,
    onSelectByName: (String) -> Unit,
) {
    val seedIndex = options.indexOfFirst { nameOf(it) == selectedName }.coerceAtLeast(0)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        DialogKicker(label)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            options.forEachIndexed { index, option ->
                ActionPill(
                    label = nameOf(option),
                    onClick = { onSelectByName(nameOf(option)) },
                    selected = nameOf(option) == selectedName,
                    modifier = if (index == seedIndex) firstChipModifier else Modifier,
                )
            }
        }
    }
}
