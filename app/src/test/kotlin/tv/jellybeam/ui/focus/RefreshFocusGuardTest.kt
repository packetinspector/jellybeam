package tv.jellybeam.ui.focus

import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** [restoreOnRefresh] wires the seat, `blocked` and the two focus reads into the guard; the predicate itself is pinned in [RefreshRestoreOwnershipTest] (docs/15 §3). */
class RefreshFocusGuardTest {

    private fun lifecycleIn(): Lifecycle {
        lateinit var registry: LifecycleRegistry
        val owner = object : LifecycleOwner {
            override val lifecycle: Lifecycle get() = registry
        }
        registry = LifecycleRegistry.createUnsafe(owner)
        registry.currentState = Lifecycle.State.RESUMED
        return registry
    }

    /** Keys the guard scrolled back through the screen's [FocusMemory.scrollTo], or (`node:`) the target's own node. */
    private val scrolled = mutableListOf<String>()

    /** How many restores one content change runs, with every other input at its eligible value. */
    private fun restores(
        screenHasFocus: Boolean = false,
        keptOutOfView: String? = null,
        windowHasFocus: Boolean = false,
        blocked: Boolean = false,
        lazyList: Boolean = true,
    ): Int {
        var runs = 0
        runTest {
            val memory = FocusMemory(null, null).apply {
                seeded = true
                if (lazyList) scrollTo = { key -> scrolled.add(key) }
                register(
                    "row:a",
                    object : FocusTarget {
                        override fun requestFocus() = true

                        override suspend fun bringIntoView() {
                            scrolled.add("node:row:a")
                        }
                    },
                )
            }
            val seat = FocusSeat().apply { this.windowHasFocus = { windowHasFocus } }
            RefreshRestoreOwner().restoreOnRefresh(
                scope = this,
                memory = memory,
                lifecycle = lifecycleIn(),
                seat = seat,
                isTop = { true },
                screenHasFocus = { screenHasFocus },
                keptOutOfView = { keptOutOfView },
                blocked = { blocked },
                restore = { runs++ },
                frame = {},
            )
            runCurrent()
        }
        return runs
    }

    @Test
    fun `a top, seeded, resumed screen that lost focus restores once`() {
        assertEquals(1, restores())
    }

    @Test
    fun `focus held in the window outside the screen blocks the restore`() {
        assertEquals(0, restores(windowHasFocus = true))
    }

    @Test
    fun `the screen's own blocked flag blocks the restore`() {
        assertEquals(0, restores(blocked = true))
    }

    @Test
    fun `a kept focus held in view runs nothing`() {
        assertEquals(0, restores(screenHasFocus = true))
        assertEquals(emptyList<String>(), scrolled)
    }

    @Test
    fun `a kept focus moved out of view is scrolled back, not re-placed`() {
        assertEquals(0, restores(screenHasFocus = true, keptOutOfView = "row:a"))
        assertEquals(listOf("row:a"), scrolled)
    }

    @Test
    fun `without a lazy list the kept focus's own node brings it into view`() {
        assertEquals(0, restores(screenHasFocus = true, keptOutOfView = "row:a", lazyList = false))
        assertEquals(listOf("node:row:a"), scrolled)
    }
}
