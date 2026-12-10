package tv.jellybeam.ui.home.common

import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import tv.jellybeam.ui.focus.FocusMemory
import tv.jellybeam.ui.focus.FocusTarget
import tv.jellybeam.ui.focus.LocalFocusGate
import tv.jellybeam.ui.focus.PlacementToken
import tv.jellybeam.ui.focus.restoreNow
import tv.jellybeam.ui.nav.LocalDrawerFocusCoordinator

/**
 * docs/15 §5 for a screen with its own [FocusMemory] (Home, QuickView, Settings): the open drawer holds a placement token so nothing records focus while it
 * animates, and closing it without navigating restores [memory], then [fallback]. A no-op outside a drawer host.
 */
@Composable
internal fun DrawerFocusRestore(memory: FocusMemory, tag: String, onOpened: () -> Unit, fallback: () -> FocusTarget?) {
    val coordinator = LocalDrawerFocusCoordinator.current ?: return
    val focusGate = LocalFocusGate.current
    val scope = rememberCoroutineScope()
    val held = remember { DrawerHold() }
    // A SideEffect, so the hooks capture this composition's [fallback].
    SideEffect {
        coordinator.onDrawerOpened = {
            onOpened()
            if (held.token == null) held.token = memory.beginPlacement()
        }
        coordinator.onDrawerClosed = { navigatingAway ->
            held.job?.cancel()
            if (!navigatingAway) {
                // Undispatched: the restore holds its own token before the drawer's is released.
                held.job = scope.launch(start = CoroutineStart.UNDISPATCHED) {
                    memory.restoreNow(focusGate, fallback = fallback, tag = tag)
                }
            }
            // Navigating away: offTop covers the window until the incoming screen places.
            held.token?.let(memory::endPlacement)
            held.token = null
            true
        }
    }
}

/** The drawer's placement token and close-time restore; touched only on the main thread. */
private class DrawerHold {
    var token: PlacementToken? = null
    var job: Job? = null
}
