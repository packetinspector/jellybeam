package tv.jellybeam

import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf

/**
 * Process-wide "app returned to foreground" signal, bumped from [MainActivity.onResume].
 * Composables key a `LaunchedEffect` on [resumeCount] to retry on foreground return
 * (e.g. [tv.jellybeam.ui.cards.CardArtImage] image-load retry). Not persisted; a trigger only.
 */
object AppForeground {
    val resumeCount: MutableIntState = mutableIntStateOf(0)

    /** `true` while [tv.jellybeam.MainActivity] is resumed: a retained screen is top only then (the
     * stack doesn't change when the player covers it), and browsing-only work waits on it. */
    val browsing: MutableState<Boolean> = mutableStateOf(false)

    /** docs/33 §1: bumped each time the app leaves the screen; an unlock lasts one visit. */
    val visit: MutableIntState = mutableIntStateOf(0)
}

/** docs/33 §1: the app left the screen when its last started Activity stops, unless it is only being recreated. */
internal fun leftTheScreen(startedAfter: Int, changingConfigurations: Boolean): Boolean = startedAfter == 0 && !changingConfigurations
