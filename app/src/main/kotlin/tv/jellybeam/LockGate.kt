package tv.jellybeam

import androidx.compose.runtime.IntState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import tv.jellybeam.data.identity
import uniffi.jellybeam_core.AccountIdentity
import uniffi.jellybeam_core.AccountInfo

/** docs/33 §1: what covers the stack, the active account's own lock or a picked account's before the switch. */
internal sealed interface Gate {
    val account: AccountInfo

    data class PostInstall(override val account: AccountInfo) : Gate

    /** A pick made during [visit]; it lapses once the app leaves the screen. */
    data class Switch(override val account: AccountInfo, val visit: Int) : Gate
}

/** docs/33 §1: a current pick asks first; a locked active account shows only once it was opened this visit. */
internal fun gateOf(active: AccountInfo?, opened: Pair<AccountIdentity, Int>?, ask: Gate.Switch?, visit: Int): Gate? = when {
    ask != null && ask.visit == visit -> ask
    active != null && active.locked && opened != (active.identity to visit) -> Gate.PostInstall(active)
    else -> null
}

/** docs/33 §1: the account opened this visit and the pick waiting on a pattern; Main thread only, entries from an older visit stop counting. */
internal class LockGate(private val visit: IntState = AppForeground.visit) {
    private var opened by mutableStateOf<Pair<AccountIdentity, Int>?>(null)
    private var ask by mutableStateOf<Gate.Switch?>(null)

    fun gate(active: AccountInfo?): Gate? = gateOf(active, opened, ask, visit.intValue)

    /** A drawer or gate pick: a locked account not opened this visit asks first; anything else runs [switch]. */
    fun pick(account: AccountInfo, switch: () -> Unit) {
        if (account.locked && opened != (account.identity to visit.intValue)) ask = Gate.Switch(account, visit.intValue) else switch()
    }

    /** The right pattern, checked during [atVisit]: a current pick of [account] switches now, its gate kept up for the cue. */
    fun accepted(account: AccountInfo, atVisit: Int, switch: () -> Unit) {
        if (ask != Gate.Switch(account, atVisit) || atVisit != visit.intValue) return
        opened = account.identity to atVisit
        switch()
    }

    /** [account] is open and nothing is asked once its success cue ends; a cue from an older visit changes nothing. */
    fun open(account: AccountInfo, atVisit: Int) {
        if (atVisit != visit.intValue) return
        opened = account.identity to atVisit
        ask = null
    }

    /** A lock set during [atVisit] leaves [account] open only while it is still the [active] one. */
    fun lockSet(account: AccountInfo, atVisit: Int, active: AccountInfo?) { if (account.identity == active?.identity) open(account, atVisit) }

    fun back() { ask = null }

    /** docs/33 §1: an unlock ends, and a pick for another account drops, once an account is installed. */
    fun installed(active: AccountInfo?) {
        if (opened?.first != active?.identity) opened = null
        if (ask?.account?.identity != active?.identity) ask = null
    }
}
