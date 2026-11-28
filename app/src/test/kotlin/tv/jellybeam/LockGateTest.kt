package tv.jellybeam

import androidx.compose.runtime.mutableIntStateOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import tv.jellybeam.data.identity
import uniffi.jellybeam_core.AccountInfo

/** docs/33 §1, §4 (issue-27 TABLE.md invariants I6, I8, I11, I12): when a lock covers the stack, and what a pick does. */
class LockGateTest {

    private val a = AccountInfo(serverUrl = "http://a.test", userId = "u-a", userName = "a", locked = true)
    private val b = AccountInfo(serverUrl = "http://b.test", userId = "u-b", userName = "b", locked = true)
    private val c = AccountInfo(serverUrl = "http://c.test", userId = "u-c", userName = "c")

    private val visit = mutableIntStateOf(0)
    private val lockGate = LockGate(visit)
    private val switches = mutableListOf<AccountInfo>()

    /** The root's active account: the epoch effect's restored row. */
    private var active: AccountInfo? = null

    private fun installed(account: AccountInfo?) {
        active = account
        lockGate.installed(account)
    }

    private fun pick(account: AccountInfo) = lockGate.pick(account) { switches += account }

    /** The gate's pad: Accepted, checked at [atVisit], then the success cue ends. */
    private fun accept(account: AccountInfo, atVisit: Int = visit.intValue) {
        lockGate.accepted(account, atVisit) { switches += account }
        lockGate.open(account, atVisit)
    }

    private fun pickAndLand(account: AccountInfo) {
        if (account != active) lockGate.pick(account) { switches += account; installed(account) }
    }

    private fun acceptAndLand(account: AccountInfo, atVisit: Int = visit.intValue) {
        lockGate.accepted(account, atVisit) { switches += account; installed(account) }
        lockGate.open(account, atVisit)
    }

    private fun leave() {
        visit.intValue++
    }

    private fun gate() = lockGate.gate(active)

    private fun AccountInfo.openAt(visit: Int) = identity to visit

    @Test
    fun `only the last started Activity stopping for good leaves the screen`() {
        assertTrue(leftTheScreen(startedAfter = 0, changingConfigurations = false))
        assertFalse(leftTheScreen(startedAfter = 0, changingConfigurations = true))
        assertFalse(leftTheScreen(startedAfter = 1, changingConfigurations = false))
        assertFalse(leftTheScreen(startedAfter = 1, changingConfigurations = true))
    }

    @Test
    fun `gateOf covers a locked active account until it is open this visit, and a current pick first`() {
        assertNull(gateOf(active = null, opened = null, ask = null, visit = 3))
        assertNull(gateOf(active = c, opened = null, ask = null, visit = 3))
        assertEquals(Gate.PostInstall(a), gateOf(active = a, opened = null, ask = null, visit = 3))
        assertNull(gateOf(active = a, opened = a.openAt(3), ask = null, visit = 3))
        assertEquals(Gate.PostInstall(a), gateOf(active = a, opened = a.openAt(2), ask = null, visit = 3))
        assertEquals(Gate.PostInstall(a), gateOf(active = a, opened = b.openAt(3), ask = null, visit = 3))
        assertEquals(Gate.Switch(b, 3), gateOf(active = a, opened = a.openAt(3), ask = Gate.Switch(b, 3), visit = 3))
        assertEquals(Gate.Switch(b, 3), gateOf(active = a, opened = null, ask = Gate.Switch(b, 3), visit = 3))
        assertNull(gateOf(active = c, opened = null, ask = Gate.Switch(b, 2), visit = 3))
        assertEquals(Gate.PostInstall(a), gateOf(active = a, opened = null, ask = Gate.Switch(b, 2), visit = 3))
    }

    @Test
    fun `an unlocked active account never gates, whatever the visit, and its picks switch at once`() {
        installed(c)
        repeat(5) {
            assertNull(gate())
            leave()
        }
        pick(c)
        assertNull(gate())
        assertEquals(listOf(c), switches)
    }

    @Test
    fun `a drawer pick of a locked account asks before any switch`() {
        installed(c)
        pick(a)
        assertEquals(Gate.Switch(a, 0), gate())
        assertTrue(switches.isEmpty())
    }

    @Test
    fun `Back on a pick's gate leaves in one step with no switch`() {
        installed(c)
        pick(a)
        lockGate.back()
        assertNull(gate())
        assertTrue(switches.isEmpty())
    }

    @Test
    fun `the right pattern switches once, and the switched-to account shows`() {
        installed(c)
        pick(a)
        lockGate.accepted(a, 0) { switches += a }
        assertEquals(listOf(a), switches)
        // The success cue plays over the switch: the gate stays until the cue ends.
        assertEquals(Gate.Switch(a, 0), gate())
        installed(a)
        lockGate.open(a, 0)
        assertNull(gate())
        assertEquals(listOf(a), switches)
    }

    @Test
    fun `a pattern accepted under an older visit opens nothing and switches nothing`() {
        installed(a)
        leave()
        accept(a, atVisit = 0)
        assertEquals(Gate.PostInstall(a), gate())
        installed(c)
        pick(b)
        leave()
        accept(b, atVisit = 1)
        assertNull(gate())
        assertTrue(switches.isEmpty())
    }

    @Test
    fun `leaving the screen gates an opened account again and drops a pending pick`() {
        installed(a)
        accept(a)
        assertNull(gate())
        pick(b)
        leave()
        assertEquals(Gate.PostInstall(a), gate())
        assertTrue(switches.isEmpty())
    }

    @Test
    fun `switching to another account ends the unlock`() {
        installed(a)
        accept(a)
        installed(c)
        installed(a)
        assertEquals(Gate.PostInstall(a), gate())
    }

    @Test
    fun `signing in again to the open account keeps it open`() {
        installed(a)
        accept(a)
        installed(a.copy(userName = "renamed"))
        assertNull(gate())
    }

    @Test
    fun `setting a lock this visit leaves the account shown until the next visit`() {
        installed(c)
        val lockedNow = c.copy(locked = true)
        active = lockedNow
        lockGate.lockSet(lockedNow, visit.intValue, active)
        assertNull(gate())
        leave()
        assertEquals(Gate.PostInstall(lockedNow), gate())
    }

    @Test
    fun `a lock set that lands after switching away opens nothing`() {
        installed(a.copy(locked = false))
        val atVisit = visit.intValue
        installed(c)
        lockGate.lockSet(a, atVisit, active)
        pick(a)
        assertEquals(Gate.Switch(a, 0), gate())
        assertTrue(switches.isEmpty())
    }

    @Test
    fun `an open from an older visit leaves the current pick asking`() {
        installed(c)
        leave()
        pick(b)
        lockGate.open(c, atVisit = 0)
        assertEquals(Gate.Switch(b, 1), gate())
    }

    @Test
    fun `a pending pick drops once another account is installed`() {
        installed(a.copy(locked = false))
        pick(b)
        pick(c)
        installed(c)
        assertNull(gate())
    }

    @Test
    fun `removing the lock never gates again`() {
        installed(a)
        accept(a)
        active = a.copy(locked = false)
        leave()
        assertNull(gate())
    }

    @Test
    fun `a locked pick from the active account's gate asks over it, and Back returns to it`() {
        installed(a)
        pick(b)
        assertEquals(Gate.Switch(b, 0), gate())
        lockGate.back()
        assertEquals(Gate.PostInstall(a), gate())
        pick(c)
        assertEquals(listOf(c), switches)
    }

    @Test
    fun `the crash prompt never opens over a lock`() {
        assertFalse(crashPromptMayOpen(externalPlayback = false, homeRooted = true, shownThisProcess = false, reauthorizing = false, gated = true))
        assertTrue(crashPromptMayOpen(externalPlayback = false, homeRooted = true, shownThisProcess = false, reauthorizing = false, gated = false))
    }

    /**
     * Every sequence up to four steps from three seeds, invariants checked after each step. A landed switch installs its
     * account (the epoch effect), and the drawer never offers the active account (`shouldSwitchServer`).
     */
    @Test
    fun `every short sequence keeps the gate invariants`() {
        val steps: List<Pair<String, LockGateTest.() -> Unit>> = listOf(
            "pickA" to { pickAndLand(a) }, "pickB" to { pickAndLand(b) }, "pickC" to { pickAndLand(c) },
            "acceptShown" to { gate()?.let { acceptAndLand(it.account) } },
            "acceptStale" to { gate()?.let { acceptAndLand(it.account, atVisit = visit.intValue - 1) } },
            "back" to { if (gate() is Gate.Switch) lockGate.back() },
            "leave" to { leave() },
            "installA" to { installed(a) }, "installC" to { installed(c) },
        )
        val seeds = listOf<LockGateTest.() -> Unit>({ installed(a) }, { installed(c) }, { installed(a); accept(a) })
        val unlockedOnly = setOf("pickC", "installC", "leave", "back")
        var runs = 0
        fun run(path: List<Int>) {
            for ((s, seed) in seeds.withIndex()) {
                val t = LockGateTest()
                t.seed()
                for (i in path) {
                    val switchesBefore = t.switches.size
                    val shownBefore = t.gate()
                    val (name, step) = steps[i]
                    t.step()
                    val shown = t.gate()
                    val where = "seed $s ${path.map { steps[it].first }} at $name"
                    // A landed switch to X leaves no gate, or X's own.
                    if (t.switches.size > switchesBefore) assertTrue(where, shown == null || shown.account == t.switches.last())
                    // I8: at most one switch per step, to a locked account only from its accepted pick.
                    assertTrue(where, t.switches.size - switchesBefore <= 1)
                    if (t.switches.size > switchesBefore) {
                        val switched = t.switches.last()
                        assertTrue(where, !switched.locked || (shownBefore is Gate.Switch && shownBefore.account == switched))
                    }
                    // I6: right after leaving, no pick is pending and nothing locked is open.
                    if (name == "leave") assertTrue(where, shown == null || shown == Gate.PostInstall(t.active!!))
                    // I11: with no lock in play the gate never shows.
                    if (s == 1 && path.all { steps[it].first in unlockedOnly }) assertNull(where, shown)
                    // I12: Back on a pick's gate leaves it in one step.
                    if (name == "back" && shownBefore is Gate.Switch) assertTrue(where, shown !is Gate.Switch)
                }
                runs++
            }
        }
        fun all(path: List<Int>) {
            if (path.isNotEmpty()) run(path)
            if (path.size < 4) steps.indices.forEach { all(path + it) }
        }
        all(emptyList())
        assertEquals(3 * (9 + 81 + 729 + 6561), runs)
    }
}
