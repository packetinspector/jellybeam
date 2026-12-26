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

    /** For the core, from the composition's lifecycle. */
    internal val screen = ScreenOwner()

    /** For the player owner, from the Activity's own resume, which can come before its composition runs. */
    internal val main = ScreenOwner()
}

/**
 * docs/02 Foreground / background, docs/17 §3: which browsing Activity is on screen. A finished one may stop after its
 * replacement is up, and that late stop must not hide the app.
 */
internal class ScreenOwner {
    private var owner: Any? = null

    fun started(who: Any) {
        owner = who
    }

    /** Whether nothing is on screen now that [who] stopped; false once another took over. */
    fun stopped(who: Any): Boolean {
        if (owner === who) owner = null
        return owner == null
    }
}

/** docs/33 §1: the app left the screen when its last started Activity stops, unless it is only being recreated. */
internal fun leftTheScreen(startedAfter: Int, changingConfigurations: Boolean): Boolean = startedAfter == 0 && !changingConfigurations
