package tv.jellybeam

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** docs/02 Foreground / background: only the Activity on screen may send the app to the background. */
class ScreenOwnerTest {
    private val first = Any()
    private val second = Any()

    @Test
    fun `the Activity on screen hides the app when it stops`() {
        val screen = ScreenOwner()
        screen.started(first)
        assertTrue(screen.stopped(first))
        assertTrue("one that stops without ever taking over", screen.stopped(second))
    }

    @Test
    fun `an exited Activity stopping after a quick reopen leaves the new one in front`() {
        val screen = ScreenOwner()
        screen.started(first)
        screen.started(second)
        assertFalse(screen.stopped(first))
        assertTrue(screen.stopped(second))
    }
}
