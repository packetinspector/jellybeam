package tv.jellybeam.player

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test
import tv.jellybeam.ui.music.AMBIENT_PAUSED_RELEASE_MS

/** docs/17 §3: the player keeps the screen on except after a pause held for the release time. */
@OptIn(ExperimentalCoroutinesApi::class)
class ScreenKeptOnTest {
    private val release = AMBIENT_PAUSED_RELEASE_MS

    /** Feeds `paused` values through [screenKeptOn]; [block] sees what it emitted so far. */
    private suspend fun TestScope.drive(block: suspend TestScope.(MutableSharedFlow<Boolean>, List<Boolean>) -> Unit): List<Boolean> {
        val paused = MutableSharedFlow<Boolean>()
        val seen = mutableListOf<Boolean>()
        val job = launch { screenKeptOn(paused).collect { seen += it } }
        runCurrent()
        block(paused, seen)
        runCurrent()
        job.cancel()
        return seen
    }

    @Test
    fun `playing keeps the screen on however long it lasts`() = runTest {
        val seen = drive { paused, _ ->
            paused.emit(false)
            advanceTimeBy(release * 3)
        }
        assertEquals(listOf(true), seen)
    }

    @Test
    fun `a pause held for the release time lets the screen go`() = runTest {
        val seen = drive { paused, soFar ->
            paused.emit(true)
            advanceTimeBy(release - 1)
            runCurrent()
            assertEquals(listOf(true), soFar.toList())
            advanceTimeBy(2)
        }
        assertEquals(listOf(true, false), seen)
    }

    @Test
    fun `resuming before the release time keeps the screen on, and a new pause counts from zero`() = runTest {
        val seen = drive { paused, _ ->
            paused.emit(true)
            advanceTimeBy(release - 1_000)
            paused.emit(false)
            paused.emit(true)
            advanceTimeBy(release - 1_000)
        }
        assertEquals(listOf(true), seen)
    }

    @Test
    fun `repeated paused values never restart the count`() = runTest {
        val seen = drive { paused, _ ->
            paused.emit(true)
            repeat(9) {
                advanceTimeBy(release / 10)
                paused.emit(true)
            }
            advanceTimeBy(release / 10 + 1)
        }
        assertEquals(listOf(true, false), seen)
    }

    @Test
    fun `resuming after the release takes the screen back`() = runTest {
        val seen = drive { paused, _ ->
            paused.emit(true)
            advanceTimeBy(release + 1)
            paused.emit(false)
        }
        assertEquals(listOf(true, false, true), seen)
    }
}
