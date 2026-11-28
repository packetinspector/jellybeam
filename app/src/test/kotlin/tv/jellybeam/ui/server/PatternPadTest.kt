package tv.jellybeam.ui.server

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.jellybeam_core.CoreException
import uniffi.jellybeam_core.LockAttempt
import uniffi.jellybeam_core.LockStep
import uniffi.jellybeam_core.LockStep.DOWN
import uniffi.jellybeam_core.LockStep.LEFT
import uniffi.jellybeam_core.LockStep.RIGHT
import uniffi.jellybeam_core.LockStep.UP

/** docs/33 §1, §3-§4: what a press does, and what the attempt machine allows while it checks, waits or opens. */
@OptIn(ExperimentalCoroutinesApi::class)
class PatternPadTest {

    private val four = listOf(UP, UP, DOWN, LEFT)
    private val fourKeys = listOf(PadKey.Up, PadKey.Up, PadKey.Down, PadKey.Left)
    private val full = List(MAX_STEPS) { UP }
    private val arrows = mapOf(PadKey.Up to UP, PadKey.Down to DOWN, PadKey.Left to LEFT, PadKey.Right to RIGHT)

    private fun step(
        entered: List<LockStep>,
        key: PadKey,
        repeat: Boolean = false,
        phase: PadPhase = PadPhase.Ready(),
        nowMs: Long = 0L,
        gate: Boolean = false,
    ) = patternStep(entered, key, repeat, phase, nowMs, gate)

    /** Twelve presses cycling every arrow; [pattern] is the steps they enter. */
    private val presses = List(MAX_STEPS) { listOf(PadKey.Up, PadKey.Right, PadKey.Down, PadKey.Left)[it % 4] }
    private val pattern = presses.map { arrows.getValue(it) }

    private fun TestScope.gate(
        onAccepted: (List<LockStep>) -> Unit = {},
        onCancel: () -> Unit = {},
        submit: suspend (List<LockStep>) -> LockAttempt,
    ) = PatternHolder(scope = this, submit = submit, onAccepted = onAccepted, onCancel = onCancel, clock = { testScheduler.currentTime })

    private fun PatternHolder.enter(count: Int) = presses.take(count).forEach { press(it, repeat = false) }

    @Test
    fun `each arrow appends its own step in order`() {
        var entered = emptyList<LockStep>()
        for ((key, expected) in arrows) {
            entered = (step(entered, key) as PadInput.Edit).steps
            assertEquals(expected, entered.last())
        }
        assertEquals(arrows.values.toList(), entered)
    }

    @Test
    fun `the thirteenth press is ignored`() {
        assertEquals(PadInput.Edit(full), step(full, PadKey.Left))
        assertEquals(PadInput.Edit(full), step(full, PadKey.Up))
        assertEquals(12, (step(full.dropLast(1), PadKey.Down) as PadInput.Edit).steps.size)
    }

    @Test
    fun `Back removes the last press and leaves on an empty pad`() {
        assertEquals(PadInput.Edit(four.dropLast(1)), step(four, PadKey.Back))
        assertEquals(PadInput.Edit(emptyList<LockStep>()), step(listOf(UP), PadKey.Back))
        assertEquals(PadInput.Cancel, step(emptyList(), PadKey.Back))
    }

    @Test
    fun `Select submits from four presses and hints below that`() {
        assertEquals(PadInput.Hint, step(four.take(1), PadKey.Select))
        assertEquals(PadInput.Hint, step(four.dropLast(1), PadKey.Select))
        assertEquals(PadInput.Submit(four), step(four, PadKey.Select))
        assertEquals(PadInput.Submit(full), step(full, PadKey.Select))
    }

    @Test
    fun `Select on an empty pad asks for the options, a hold included`() {
        assertEquals(PadInput.Options, step(emptyList(), PadKey.Select))
        assertEquals(PadInput.Options, step(emptyList(), PadKey.Select, phase = PadPhase.Ready(30_000L), nowMs = 1_000L))
    }

    @Test
    fun `a held key counts once`() {
        for (key in PadKey.entries) {
            assertEquals("$key", PadInput.Edit(four), step(four, key, repeat = true))
            assertEquals("$key", PadInput.Edit(emptyList<LockStep>()), step(emptyList(), key, repeat = true))
        }
    }

    @Test
    fun `a wait blocks every press until its time`() {
        val waiting = PadAttempt().missed(waitMs = 30_000L, nowMs = 1_000L)
        assertEquals(PadPhase.Ready(31_000L), waiting.phase)
        assertEquals(PadInput.Edit(four), step(four, PadKey.Select, phase = waiting.phase, nowMs = 30_999L))
        assertEquals(PadInput.Edit(four), step(four, PadKey.Up, phase = waiting.phase, nowMs = 5_000L))
        assertEquals(PadInput.Submit(four), step(four, PadKey.Select, phase = waiting.phase, nowMs = 31_000L))
    }

    @Test
    fun `Back leaves during a wait`() {
        val waiting = PadPhase.Ready(60_000L)
        assertEquals(PadInput.Cancel, step(emptyList(), PadKey.Back, phase = waiting, nowMs = 10_000L))
        assertEquals(PadInput.Cancel, step(four, PadKey.Back, phase = waiting, nowMs = 10_000L))
    }

    @Test
    fun `on the gate Back always leaves, presses entered included`() {
        assertEquals(PadInput.Cancel, step(four, PadKey.Back, gate = true))
        assertEquals(PadInput.Cancel, step(listOf(UP), PadKey.Back, gate = true))
        assertEquals(PadInput.Cancel, step(emptyList(), PadKey.Back, gate = true))
    }

    @Test
    fun `on the gate every arrow from the fourth is checked and Select ends the entry`() {
        assertEquals(PadInput.Edit(four.take(3)), step(four.take(2), PadKey.Down, gate = true))
        assertEquals(PadInput.Submit(four), step(four.dropLast(1), PadKey.Left, gate = true))
        assertEquals(PadInput.Submit(full), step(full.dropLast(1), PadKey.Up, gate = true))
        assertEquals(PadInput.Edit(full), step(full, PadKey.Up, gate = true))
        assertEquals(PadInput.End, step(four, PadKey.Select, gate = true))
        assertEquals("under four presses OK is the way out", PadInput.Options, step(listOf(UP), PadKey.Select, gate = true))
        assertEquals(PadInput.Options, step(four.dropLast(1), PadKey.Select, gate = true))
        assertEquals(PadInput.Options, step(emptyList(), PadKey.Select, gate = true))
        assertEquals(PadInput.Edit(four.dropLast(1)), step(four.dropLast(1), PadKey.Left, phase = PadPhase.Ready(5_000L), nowMs = 1_000L, gate = true))
    }

    @Test
    fun `the set flow submits only on OK`() {
        assertEquals(PadInput.Edit(four), step(four.dropLast(1), PadKey.Left))
        assertEquals(PadInput.Edit(full), step(full.dropLast(1), PadKey.Up))
    }

    @Test
    fun `an opening pattern ignores every key`() {
        for (key in PadKey.entries) {
            assertEquals("$key", PadInput.Edit(four), step(four, key, phase = PadPhase.Opening, nowMs = 1_000_000L))
            assertEquals("$key", PadInput.Edit(emptyList<LockStep>()), step(emptyList(), key, phase = PadPhase.Opening))
        }
    }

    @Test
    fun `every miss gets its own id, a wait too`() {
        val ids = listOf(LockAttempt.Rejected(0uL), LockAttempt.Rejected(0uL), LockAttempt.Waiting(5_000uL))
            .runningFold(PadAttempt()) { attempt, result -> attempt.answered(result, MAX_STEPS, nowMs = 0L)!! }
            .map { it.missId }
        assertEquals(listOf(0, 1, 2, 3), ids)
    }

    @Test
    fun `a wait holds for its time, a free reject ends only a full pad and never holds`() {
        assertEquals(PadPhase.Ready(11_000L), PadAttempt().answered(LockAttempt.Waiting(10_000uL), MIN_STEPS, nowMs = 1_000L)!!.phase)
        for (size in MIN_STEPS until MAX_STEPS) assertNull("$size", PadAttempt().answered(LockAttempt.Rejected(0uL), size, nowMs = 0L))
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.NotIt), 1), PadAttempt().answered(LockAttempt.Rejected(0uL), MAX_STEPS, nowMs = 1_000L))
    }

    @Test
    fun `an accepted pattern opens without a miss, at any length`() {
        for (size in MIN_STEPS..MAX_STEPS) assertEquals(PadAttempt(PadPhase.Opening), PadAttempt().answered(LockAttempt.Accepted, size, nowMs = 0L))
    }

    @Test
    fun `an ended entry shakes with the note from four presses and hints below`() {
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.NotIt), 1), PadAttempt().ended(MIN_STEPS))
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.Short), 0), PadAttempt().ended(MIN_STEPS - 1))
    }

    @Test
    fun `a hint keeps the hold running and an edit clears it`() {
        val hinted = PadAttempt().missed(waitMs = 30_000L, nowMs = 0L).hinted()
        assertEquals(PadPhase.Ready(30_000L, note = PadNote.Short), hinted.phase)
        assertEquals(PadPhase.Ready(), hinted.edited().phase)
        assertEquals(PadPhase.Opening, PadAttempt(PadPhase.Opening).hinted().phase)
    }

    @Test
    fun `a take that refuses shakes, then clears the pad and reports the miss`() = runTest {
        var missed = 0
        val holder = PatternHolder(scope = this, take = { false }, onMissed = { missed++ }, clock = { 0L })
        (fourKeys + PadKey.Select).forEach { holder.press(it, repeat = false) }
        assertEquals(1, holder.attempt.missId)
        advanceTimeBy(SHAKE_MS - 1L)
        runCurrent()
        assertEquals(four, holder.entered)
        assertEquals(0, missed)
        advanceTimeBy(1L)
        runCurrent()
        assertTrue(holder.entered.isEmpty())
        assertEquals(1, missed)
    }

    @Test
    fun `a take that accepts leaves the pad as it is`() = runTest {
        var taken: List<LockStep>? = null
        val holder = PatternHolder(scope = this, take = { taken = it; true }, clock = { 0L })
        (fourKeys + PadKey.Select).forEach { holder.press(it, repeat = false) }
        runCurrent()
        assertEquals(four, taken)
        assertEquals(PadAttempt(), holder.attempt)
        assertEquals(four, holder.entered)
    }

    @Test
    fun `at cold start arrows then OK on the gate still reach the other servers`() = runTest {
        var asked = 0
        val gate = PatternHolder(scope = this, submit = { LockAttempt.Rejected(0uL) }, onOptions = { asked++; true }, clock = { 0L })
        listOf(PadKey.Down, PadKey.Down, PadKey.Select).forEach { gate.press(it, repeat = false) }
        assertEquals(1, asked)
        assertEquals("the abandoned presses are dropped", emptyList<LockStep>(), gate.entered)
        gate.press(PadKey.Down, repeat = false)
        assertEquals("coming back starts a fresh entry", listOf(DOWN), gate.entered)
    }

    @Test
    fun `Select on an empty pad goes to the options, or hints when there are none`() = runTest {
        var asked = 0
        val withOptions = PatternHolder(scope = this, onOptions = { asked++; true }, clock = { 0L })
        withOptions.press(PadKey.Select, repeat = false)
        assertEquals(1, asked)
        assertEquals(PadAttempt(), withOptions.attempt)
        val without = PatternHolder(scope = this, clock = { 0L })
        without.press(PadKey.Select, repeat = false)
        assertEquals(PadPhase.Ready(note = PadNote.Short), without.attempt.phase)
    }


    @Test
    fun `the set flow takes nothing until OK`() = runTest {
        var taken: List<LockStep>? = null
        val holder = PatternHolder(scope = this, take = { taken = it; true }, clock = { 0L })
        presses.forEach { holder.press(it, repeat = false) }
        runCurrent()
        assertNull(taken)
        holder.press(PadKey.Select, repeat = false)
        assertEquals(pattern, taken)
    }

    @Test
    fun `checks start at the fourth press and run through the twelfth, in press order`() = runTest {
        val sent = mutableListOf<List<LockStep>>()
        val holder = gate { sent += it; LockAttempt.Rejected(0uL) }
        holder.enter(MIN_STEPS - 1)
        runCurrent()
        assertTrue(sent.isEmpty())
        presses.drop(MIN_STEPS - 1).forEach { holder.press(it, repeat = false) }
        runCurrent()
        assertEquals((MIN_STEPS..MAX_STEPS).map { pattern.take(it) }, sent)
    }

    @Test
    fun `a press during a running check is kept and checked next`() = runTest {
        val answer = CompletableDeferred<LockAttempt>()
        val sent = mutableListOf<List<LockStep>>()
        val holder = gate { sent += it; if (it.size == MIN_STEPS) answer.await() else LockAttempt.Rejected(0uL) }
        holder.enter(MIN_STEPS + 1)
        runCurrent()
        assertEquals(pattern.take(MIN_STEPS + 1), holder.entered)
        assertEquals(listOf(pattern.take(MIN_STEPS)), sent)
        answer.complete(LockAttempt.Rejected(0uL))
        runCurrent()
        assertEquals(listOf(pattern.take(MIN_STEPS), pattern.take(MIN_STEPS + 1)), sent)
    }

    @Test
    fun `a free reject shows nothing and keeps the entry`() = runTest {
        val holder = gate { LockAttempt.Rejected(0uL) }
        holder.enter(MIN_STEPS + 1)
        runCurrent()
        assertEquals(PadAttempt(), holder.attempt)
        assertEquals(pattern.take(MIN_STEPS + 1), holder.entered)
    }

    @Test
    fun `the right pattern at the sixth press opens, then reports after the cue`() = runTest {
        var accepted: List<LockStep>? = null
        val holder = gate(onAccepted = { accepted = it }) { if (it.size == 6) LockAttempt.Accepted else LockAttempt.Rejected(0uL) }
        holder.enter(6)
        runCurrent()
        assertEquals(PadPhase.Opening, holder.attempt.phase)
        advanceTimeBy(CUE_MS - 1L)
        runCurrent()
        assertNull(accepted)
        advanceTimeBy(1L)
        runCurrent()
        assertEquals(pattern.take(6), accepted)
        advanceTimeBy(RESET_MS)
        runCurrent()
        assertEquals(PadPhase.Opening, holder.attempt.phase)
    }

    @Test
    fun `a four press check that hits a wait ends the entry and holds for it`() = runTest {
        val holder = gate { if (it.size == MIN_STEPS) LockAttempt.Waiting(30_000uL) else LockAttempt.Rejected(0uL) }
        holder.enter(6)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(30_000L), missId = 1), holder.attempt)
        assertTrue(holder.entered.isEmpty())
        holder.enter(MIN_STEPS)
        runCurrent()
        assertTrue(holder.entered.isEmpty())
    }

    @Test
    fun `five wrong entries wait 30 s at the next start, then the right six presses open`() = runTest {
        val right = pattern.take(6)
        val lock = FakeLock(right) { testScheduler.currentTime }
        var accepted: List<LockStep>? = null
        val holder = gate(onAccepted = { accepted = it }) { lock.check(it) }
        repeat(5) {
            (List(6) { PadKey.Down } + PadKey.Select).forEach { holder.press(it, repeat = false) }
            runCurrent()
            assertEquals("$it", PadPhase.Ready(note = PadNote.NotIt), holder.attempt.phase)
        }
        holder.enter(6)
        runCurrent()
        assertEquals(PadPhase.Ready(30_000L), holder.attempt.phase)
        assertTrue(holder.entered.isEmpty())
        advanceTimeBy(30_000L)
        holder.enter(6)
        runCurrent()
        assertEquals(PadPhase.Opening, holder.attempt.phase)
        advanceTimeBy(CUE_MS.toLong())
        runCurrent()
        assertEquals(right, accepted)
    }

    @Test
    fun `OK while an earlier check runs still opens the right pattern, with no note`() = runTest {
        val answer = CompletableDeferred<LockAttempt>()
        val sent = mutableListOf<List<LockStep>>()
        var accepted: List<LockStep>? = null
        val holder = gate(onAccepted = { accepted = it }) {
            sent += it
            if (it.size == MIN_STEPS) answer.await() else if (it == pattern.take(5)) LockAttempt.Accepted else LockAttempt.Rejected(0uL)
        }
        holder.enter(5)
        runCurrent()
        holder.press(PadKey.Select, repeat = false)
        runCurrent()
        assertEquals(PadAttempt(), holder.attempt)
        answer.complete(LockAttempt.Rejected(0uL))
        runCurrent()
        assertEquals(listOf(pattern.take(MIN_STEPS), pattern.take(5)), sent)
        assertEquals(PadAttempt(PadPhase.Opening), holder.attempt)
        advanceTimeBy(MISS_NOTE_MS)
        runCurrent()
        assertEquals(pattern.take(5), accepted)
        assertEquals(PadAttempt(PadPhase.Opening), holder.attempt)
    }

    @Test
    fun `a rejected twelfth press ends the entry with the note`() = runTest {
        val holder = gate { LockAttempt.Rejected(0uL) }
        holder.enter(MAX_STEPS)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.NotIt), missId = 1), holder.attempt)
        assertTrue(holder.entered.isEmpty())
    }

    @Test
    fun `a check that fails ends the entry and holds 30 s, never leaving the pad`() = runTest {
        var cancelled = 0
        val holder = gate(onCancel = { cancelled++ }) { throw CoreException.InvalidLock() }
        holder.enter(MIN_STEPS)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(FAIL_HOLD_MS), missId = 1), holder.attempt)
        assertTrue(holder.entered.isEmpty())
        assertEquals(0, cancelled)
    }

    @Test
    fun `a two second pause ends the entry with the note, or the hint when short`() = runTest {
        val holder = gate { LockAttempt.Rejected(0uL) }
        holder.enter(2)
        advanceTimeBy(RESET_MS - 1)
        runCurrent()
        assertEquals(pattern.take(2), holder.entered)
        holder.press(presses[2], repeat = false)
        advanceTimeBy(RESET_MS - 1)
        runCurrent()
        assertEquals(pattern.take(3), holder.entered)
        advanceTimeBy(1L)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.Short)), holder.attempt)
        assertTrue(holder.entered.isEmpty())
        holder.enter(5)
        advanceTimeBy(RESET_MS)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.NotIt), missId = 1), holder.attempt)
        assertTrue(holder.entered.isEmpty())
    }

    @Test
    fun `the note stays two and a half seconds or until the next press`() = runTest {
        val holder = gate { LockAttempt.Rejected(0uL) }
        holder.enter(MIN_STEPS)
        holder.press(PadKey.Select, repeat = false)
        runCurrent()
        advanceTimeBy(MISS_NOTE_MS - 1)
        runCurrent()
        assertEquals(PadPhase.Ready(note = PadNote.NotIt), holder.attempt.phase)
        advanceTimeBy(1L)
        runCurrent()
        assertEquals(PadPhase.Ready(), holder.attempt.phase)
        holder.enter(MIN_STEPS)
        holder.press(PadKey.Select, repeat = false)
        holder.press(PadKey.Up, repeat = false)
        assertEquals(PadPhase.Ready(), holder.attempt.phase)
        assertEquals(listOf(UP), holder.entered)
    }

    @Test
    fun `Select mid-entry ends it, with the note once its queued checks answer`() = runTest {
        val answer = CompletableDeferred<LockAttempt>()
        val sent = mutableListOf<List<LockStep>>()
        val holder = gate { sent += it; answer.await() }
        holder.enter(6)
        runCurrent()
        holder.press(PadKey.Select, repeat = false)
        runCurrent()
        assertEquals(PadAttempt(), holder.attempt)
        assertTrue(holder.entered.isEmpty())
        answer.complete(LockAttempt.Rejected(0uL))
        runCurrent()
        assertEquals((MIN_STEPS..6).map { pattern.take(it) }, sent)
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.NotIt), missId = 1), holder.attempt)
        holder.enter(2)
        holder.press(PadKey.Select, repeat = false)
        runCurrent()
        assertEquals(PadAttempt(PadPhase.Ready(note = PadNote.Short), missId = 1), holder.attempt)
        assertTrue(holder.entered.isEmpty())
    }

    @Test
    fun `Back on the gate leaves with presses entered`() = runTest {
        var cancelled = 0
        val holder = gate(onCancel = { cancelled++ }) { LockAttempt.Rejected(0uL) }
        holder.enter(5)
        holder.press(PadKey.Back, repeat = false)
        assertEquals(1, cancelled)
        assertEquals(pattern.take(5), holder.entered)
    }

    @Test
    fun `a late answer from an ended entry never ends or holds the next one`() = runTest {
        val answer = CompletableDeferred<LockAttempt>()
        val holder = gate { if (it == pattern.take(MIN_STEPS)) answer.await() else LockAttempt.Rejected(0uL) }
        holder.enter(MIN_STEPS)
        runCurrent()
        holder.press(PadKey.Select, repeat = false)
        holder.press(PadKey.Down, repeat = false)
        answer.complete(LockAttempt.Waiting(30_000uL))
        runCurrent()
        assertEquals(PadAttempt(), holder.attempt)
        assertEquals(listOf(DOWN), holder.entered)
    }

    @Test
    fun `a late Accepted still opens`() = runTest {
        val answer = CompletableDeferred<LockAttempt>()
        var accepted: List<LockStep>? = null
        val holder = gate(onAccepted = { accepted = it }) { answer.await() }
        holder.enter(MIN_STEPS)
        runCurrent()
        holder.press(PadKey.Select, repeat = false)
        answer.complete(LockAttempt.Accepted)
        runCurrent()
        assertEquals(PadPhase.Opening, holder.attempt.phase)
        advanceTimeBy(CUE_MS.toLong())
        runCurrent()
        assertEquals(pattern.take(MIN_STEPS), accepted)
        advanceTimeBy(MISS_NOTE_MS)
        runCurrent()
        assertEquals(PadPhase.Opening, holder.attempt.phase)
    }
}

/** The core's rule (core/ffi/src/lock.rs `attempt`): a 4-press check starts an entry, first counting the last unopened one as a miss, and waits 30 s from the 5th miss; longer checks count only inside an open entry. */
private class FakeLock(private val pattern: List<LockStep>, private val now: () -> Long) {
    private var open = false
    private var misses = 0
    private var waitUntil = 0L

    fun check(steps: List<LockStep>): LockAttempt {
        if (steps.size == MIN_STEPS) {
            if (open && ++misses >= 5) waitUntil = now() + 30_000L
            open = false
            if (now() < waitUntil) return LockAttempt.Waiting((waitUntil - now()).toULong())
        } else if (!open) {
            return LockAttempt.Rejected(0uL)
        }
        open = steps != pattern
        if (open) return LockAttempt.Rejected(0uL)
        misses = 0
        return LockAttempt.Accepted
    }
}
