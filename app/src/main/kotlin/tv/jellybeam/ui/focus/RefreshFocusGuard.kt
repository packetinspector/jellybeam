package tv.jellybeam.ui.focus

import androidx.compose.runtime.withFrameNanos
import androidx.lifecycle.Lifecycle
import kotlinx.coroutines.CoroutineScope

/**
 * docs/15 §3: the body of a screen's content-change trigger, with the guard wired once. After [frame] it restores
 * only when [refreshGuardEligible] holds from live reads: [isTop], [memory], the RESUMED [lifecycle], and whether
 * the screen's own root ([screenHasFocus]) or the window outside it ([seat]) holds focus. A key from [keptOutOfView]
 * is a kept focus the refresh moved out of view: it is owed a scroll, not a placement, through the screen's
 * [FocusMemory.scrollTo] (a lazy list) or else its own node's scrollers; [blocked] holds the restore back (an open drawer).
 */
internal suspend fun RefreshRestoreOwner.restoreOnRefresh(
    scope: CoroutineScope,
    memory: FocusMemory,
    lifecycle: Lifecycle,
    seat: FocusSeat?,
    isTop: () -> Boolean,
    screenHasFocus: () -> Boolean,
    restore: suspend () -> Unit,
    keptOutOfView: () -> String? = { null },
    blocked: () -> Boolean = { false },
    frame: suspend () -> Unit = { withFrameNanos {} },
) = onContentChanged(
    scope = scope,
    frame = frame,
    eligible = { ownTokens ->
        !blocked() &&
            refreshGuardEligible(
                isTop = isTop(),
                seeded = memory.seeded,
                resumed = lifecycle.currentState == Lifecycle.State.RESUMED,
                hasFocus = screenHasFocus() && keptOutOfView() == null,
                focusElsewhere = seat?.focusElsewhere(screenHasFocus()) == true,
                frozenByOthers = memory.frozenBesides(ownTokens),
            )
    },
    restore = {
        val kept = keptOutOfView()
        if (kept == null) restore() else memory.scrollTo?.invoke(kept) ?: memory.target(kept)?.bringIntoView()
    },
)
