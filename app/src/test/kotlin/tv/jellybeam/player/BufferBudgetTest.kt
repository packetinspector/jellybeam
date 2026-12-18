package tv.jellybeam.player

import androidx.media3.common.C
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** docs/18: the automatic, heap-bounded buffer's numbers and decisions. */
class BufferBudgetTest {
    private val mib = 1024L * 1024L

    @Test
    fun `level 0 keeps the fixed 15 s floor, 60 s ceiling and 64 MiB target`() {
        assertEquals(15_000L, BufferBudget.minMediaMs(speed = 1f, level = 0))
        assertEquals(60_000L, BufferBudget.maxMs(0))
        assertEquals(64L * mib, BufferBudget.targetBytes(0))
        assertEquals(BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS, BufferBudget.floorMediaMs(speed = 1f))
    }

    @Test
    fun `each level doubles the byte target and the max seconds`() {
        assertEquals(120_000L, BufferBudget.maxMs(1))
        assertEquals(480_000L, BufferBudget.maxMs(3))
        assertEquals(128L * mib, BufferBudget.targetBytes(1))
        assertEquals(512L * mib, BufferBudget.targetBytes(3))
    }

    @Test
    fun `the ceiling is max heap minus what others use minus the margin`() {
        // Others use 200 - 40 - 100 = 60 MiB; the margin is max(8 MiB, 256 / 8 = 32 MiB).
        val ceiling = BufferBudget.ceilingBytes(256L * mib, 200L * mib, 40L * mib, allocatorHeldBytes = 100L * mib)
        assertEquals(164L * mib, ceiling)
    }

    @Test
    fun `bytes the allocator holds are not counted against the ceiling`() {
        val without = BufferBudget.ceilingBytes(256L * mib, 200L * mib, 40L * mib, allocatorHeldBytes = 0L)
        val with = BufferBudget.ceilingBytes(256L * mib, 200L * mib, 40L * mib, allocatorHeldBytes = 100L * mib)
        assertEquals(100L * mib, with - without)
    }

    @Test
    fun `a small heap keeps an 8 MiB margin`() {
        assertEquals(30L * mib, BufferBudget.ceilingBytes(48L * mib, 20L * mib, 10L * mib, allocatorHeldBytes = 0L))
    }

    @Test
    fun `a full heap gives a ceiling of zero, never negative`() {
        assertEquals(0L, BufferBudget.ceilingBytes(64L * mib, 64L * mib, 0L, allocatorHeldBytes = 0L))
    }

    @Test
    fun `heap headroom is a growable heap or four percent free counting unused allocations`() {
        assertTrue(BufferBudget.heapHeadroom(100L * mib, 99L * mib, 0L, unusedAllocatorBytes = 0L))
        assertTrue(BufferBudget.heapHeadroom(100L * mib, 100L * mib, 2L * mib, unusedAllocatorBytes = 2L * mib))
        assertFalse(BufferBudget.heapHeadroom(100L * mib, 100L * mib, 1L * mib, unusedAllocatorBytes = 2L * mib))
    }

    private fun load(
        buffered: Long,
        wasLoading: Boolean = false,
        speed: Float = 1f,
        allocated: Long = 0L,
        level: Int = 0,
        ceiling: Long = 1_000L * mib,
        headroom: Boolean = true,
    ) = BufferBudget.shouldLoad(wasLoading, buffered, speed, allocated, level, ceiling, headroom)

    @Test
    fun `below the floor loads past the ceiling but not without heap headroom`() {
        assertTrue(load(buffered = 1_000L, allocated = 50L * mib, ceiling = 0L))
        assertFalse(load(buffered = 1_000L, headroom = false))
    }

    @Test
    fun `below the min the ceiling bounds loading`() {
        assertTrue(load(buffered = 5_000L, allocated = 10L * mib, ceiling = 100L * mib))
        assertFalse(load(buffered = 5_000L, allocated = 100L * mib, ceiling = 100L * mib))
        assertFalse(load(buffered = 5_000L, allocated = 10L * mib, ceiling = 100L * mib, headroom = false))
    }

    @Test
    fun `between min and max loading keeps its last decision`() {
        assertTrue(load(buffered = 30_000L, wasLoading = true, allocated = 10L * mib))
        assertFalse(load(buffered = 30_000L, wasLoading = false, allocated = 10L * mib))
    }

    @Test
    fun `reaching the byte target or the ceiling stops loading`() {
        assertFalse(load(buffered = 30_000L, wasLoading = true, allocated = 64L * mib))
        assertFalse(load(buffered = 30_000L, wasLoading = true, allocated = 40L * mib, ceiling = 40L * mib))
        assertTrue(load(buffered = 30_000L, wasLoading = true, allocated = 64L * mib, level = 1))
    }

    @Test
    fun `reaching max seconds stops loading, and a raised level lifts it`() {
        assertFalse(load(buffered = 60_000L, wasLoading = true))
        assertTrue(load(buffered = 60_000L, wasLoading = true, level = 1))
        assertFalse(load(buffered = 120_000L, wasLoading = true, level = 1))
    }

    @Test
    fun `a cap reached stays stopped until the buffer drains below the min`() {
        var loading = false
        loading = load(buffered = 10_000L, wasLoading = loading, allocated = 20L * mib)
        assertTrue(loading)
        loading = load(buffered = 30_000L, wasLoading = loading, allocated = 50L * mib)
        assertTrue(loading)
        loading = load(buffered = 40_000L, wasLoading = loading, allocated = 64L * mib)
        assertFalse(loading)
        loading = load(buffered = 20_000L, wasLoading = loading, allocated = 30L * mib)
        assertFalse(loading)
        loading = load(buffered = 14_000L, wasLoading = loading, allocated = 20L * mib)
        assertTrue(loading)
    }

    @Test
    fun `at 2x the floor is twice the rebuffer threshold in media time`() {
        assertFalse(load(buffered = 3_000L, ceiling = 0L))
        assertTrue(load(buffered = 3_000L, speed = 2f, ceiling = 0L))
        assertEquals(30_000L, BufferBudget.minMediaMs(speed = 2f, level = 0))
    }

    @Test
    fun `the cap is the byte target bounded by the ceiling`() {
        assertEquals(64L * mib, BufferBudget.capBytes(0, ceiling = 1_000L * mib))
        assertEquals(40L * mib, BufferBudget.capBytes(2, ceiling = 40L * mib))
    }

    @Test
    fun `a new rebuffer with little buffered raises the level`() {
        assertEquals(BufferBudget.Rebuffers(level = 1, seenMs = 5_000L), BufferBudget.nextLevel(0, C.TIME_UNSET, 5_000L, 500L))
    }

    @Test
    fun `the same rebuffer seen again does not raise the level`() {
        assertEquals(BufferBudget.Rebuffers(level = 1, seenMs = 5_000L), BufferBudget.nextLevel(1, 5_000L, 5_000L, 500L))
    }

    @Test
    fun `no rebuffer does not raise the level`() {
        assertEquals(BufferBudget.Rebuffers(level = 1, seenMs = 5_000L), BufferBudget.nextLevel(1, 5_000L, C.TIME_UNSET, 0L))
    }

    @Test
    fun `a stall with a full buffer, like a track switch, does not raise the level`() {
        assertEquals(BufferBudget.Rebuffers(level = 0, seenMs = 5_000L), BufferBudget.nextLevel(0, C.TIME_UNSET, 5_000L, 30_000L))
        assertEquals(
            0,
            BufferBudget.nextLevel(0, C.TIME_UNSET, 5_000L, BufferingInfo.REBUFFER_RESUME_THRESHOLD_MS).level,
        )
    }

    @Test
    fun `the level stops at three`() {
        var r = BufferBudget.Rebuffers(level = 0, seenMs = C.TIME_UNSET)
        for (stall in 1L..5L) r = BufferBudget.nextLevel(r.level, r.seenMs, stall * 1_000L, 0L)
        assertEquals(3, r.level)
    }
}
