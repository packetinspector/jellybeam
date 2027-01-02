package tv.jellybeam.ui.settings.collections

import androidx.compose.ui.input.key.Key
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.jellybeam_core.HomeCollection
import uniffi.jellybeam_core.HomeCollectionPicker
import uniffi.jellybeam_core.PickableCollection

private const val ME = "acct-test"

private fun pickable(id: String, letter: String, name: String = "name $id") = PickableCollection(id = id, name = name, letter = letter, count = 2u)

/** Rows 0..6 under letters A A A B C C D. */
private val list = listOf(
    pickable("a1", "A"),
    pickable("a2", "A"),
    pickable("a3", "A"),
    pickable("b1", "B"),
    pickable("c1", "C"),
    pickable("c2", "C"),
    pickable("d1", "D"),
)

private fun chosen(vararg ids: String) = ids.map { ChosenCollection(it, "name $it") }

private fun picker(collections: List<PickableCollection> = list, complete: Boolean = true) =
    HomeCollectionPicker(accountKey = ME, collections = collections, complete = complete, alwaysFirst = emptyList())

private fun page(vararg ids: String, collections: List<PickableCollection> = list) =
    openedPage(picker(collections), ids.map { HomeCollection(ME, it, "name $it") })

private fun CollectionsPageState.press(key: Key, repeat: Int = 0) = pressCollections(this, key, repeat)

// Key is a value class, which Kotlin bars from vararg.
private fun CollectionsPageState.after(first: Key, second: Key? = null, third: Key? = null, fourth: Key? = null) =
    listOfNotNull(first, second, third, fourth).fold(this) { state, key -> state.press(key).state }

class CollectionsPageModelTest {

    @Test
    fun `the cursor opens on the first collection, or on the first chosen one the server still has`() {
        assertEquals(0, page().leftIndex)
        assertEquals(PageColumn.LEFT, page().column)
        assertEquals(4, page("gone", "c1", "a2").leftIndex)
        assertEquals(0, page("gone").leftIndex)
    }

    @Test
    fun `saved rows keep their order, once each, under the live name, for this account only`() {
        val saved = listOf(
            HomeCollection(ME, "c1", "old name"),
            HomeCollection("acct-other", "a1", "theirs"),
            HomeCollection(ME, "gone", "Deleted set"),
            HomeCollection(ME, "c1", "older name"),
        )

        val opened = openedPage(picker(), saved)

        assertEquals(listOf(ChosenCollection("c1", "name c1"), ChosenCollection("gone", "Deleted set")), opened.chosen)
    }

    @Test
    fun `a collection is deleted only when the list is complete and lacks it`() {
        assertTrue(page("gone").isDeleted("gone"))
        assertFalse(page("c1").isDeleted("c1"))
        assertFalse(openedPage(picker(complete = false), emptyList()).isDeleted("gone"))
    }

    @Test
    fun `up and down move one row and do not wrap`() {
        assertEquals(0, page().after(Key.DirectionUp).leftIndex)
        assertEquals(2, page().after(Key.DirectionDown, Key.DirectionDown).leftIndex)
        assertEquals(6, page("d1").after(Key.DirectionDown).leftIndex)
    }

    @Test
    fun `every third repeat of a held Down jumps to the next letter and stops at the last`() {
        val step = page().press(Key.DirectionDown, repeat = 3).state
        assertEquals(3, step.leftIndex)
        assertEquals("B", step.jump)
        assertEquals(1, page().press(Key.DirectionDown, repeat = 2).state.leftIndex)
        assertNull(page().press(Key.DirectionDown, repeat = 2).state.jump)
        assertEquals(4, step.press(Key.DirectionDown, repeat = 6).state.leftIndex)
        assertEquals(6, page("d1").press(Key.DirectionDown, repeat = 3).state.leftIndex)
    }

    @Test
    fun `a held Up jumps to the start of the letter, then to the one before`() {
        val inC = page("c2")

        val start = inC.press(Key.DirectionUp, repeat = 3).state
        assertEquals(4, start.leftIndex)
        assertEquals("C", start.jump)
        val before = start.press(Key.DirectionUp, repeat = 6).state
        assertEquals(3, before.leftIndex)
        val first = before.press(Key.DirectionUp, repeat = 9).state
        assertEquals(0, first.leftIndex)
        assertEquals(0, first.press(Key.DirectionUp, repeat = 12).state.leftIndex)
    }

    @Test
    fun `a letter still shown follows the cursor and is not shown again at the end`() {
        val atB = page().press(Key.DirectionDown, repeat = 3).state

        assertEquals("C", atB.press(Key.DirectionDown, repeat = 4).state.jump)
        assertNull(page("d1").press(Key.DirectionDown, repeat = 3).state.jump)
    }

    @Test
    fun `a held Right, Left or OK does nothing, so it never runs on to Remove or the menu`() {
        val onMove = page("a1", "b1").after(Key.DirectionRight)

        listOf(Key.DirectionRight, Key.DirectionLeft, Key.DirectionCenter).forEach {
            assertEquals(CollectionsStep(onMove), onMove.press(it, repeat = 1))
            assertEquals(CollectionsStep(page("a1")), page("a1").press(it, repeat = 1))
        }
    }

    @Test
    fun `OK ticks a collection last and unticks it again, marking only the tick as added`() {
        val ticked = page("c1").after(Key.DirectionUp).press(Key.DirectionCenter)
        assertEquals(chosen("c1", "b1"), ticked.state.chosen)
        assertEquals("b1", ticked.state.added)

        val unticked = ticked.state.press(Key.Enter)
        assertEquals(chosen("c1"), unticked.state.chosen)
        assertNull(unticked.state.added)
    }

    @Test
    fun `a held OK does not toggle again`() {
        val held = page("c1").press(Key.DirectionCenter, repeat = 1)

        assertEquals(chosen("c1"), held.state.chosen)
        assertNull(held.effect)
    }

    @Test
    fun `right goes to the same collection, else to the last row, and says so when none is chosen`() {
        val same = page("c1", "a1").after(Key.DirectionRight)
        assertEquals(PageColumn.RIGHT, same.column)
        assertEquals(0, same.rightIndex)
        assertEquals(1, page("c1", "a1").after(Key.DirectionDown, Key.DirectionRight).rightIndex)

        val none = page().press(Key.DirectionRight)
        assertEquals(PageColumn.LEFT, none.state.column)
        assertEquals(CollectionsEffect.ToastNoneChosen, none.effect)
    }

    @Test
    fun `left from the left column opens the menu and back leaves the page`() {
        assertEquals(CollectionsEffect.OpenRail, page().press(Key.DirectionLeft).effect)
        assertEquals(CollectionsEffect.LeavePage, page().press(Key.Back).effect)
        assertEquals(CollectionsEffect.LeavePage, page("c1").after(Key.DirectionRight).press(Key.Back).effect)
    }

    @Test
    fun `left from Remove reaches Move, then the left column on the same collection`() {
        val remove = page("c1", "a2").after(Key.DirectionRight, Key.DirectionDown, Key.DirectionRight, Key.DirectionRight)
        assertEquals(RowButton.REMOVE, remove.button)
        assertEquals(1, remove.rightIndex)

        val move = remove.after(Key.DirectionLeft)
        assertEquals(RowButton.MOVE, move.button)
        assertEquals(PageColumn.RIGHT, move.column)

        val left = move.after(Key.DirectionLeft)
        assertEquals(PageColumn.LEFT, left.column)
        assertEquals(1, left.leftIndex)
    }

    @Test
    fun `leaving the right column on a deleted row keeps the left cursor`() {
        val left = page("c1", "gone").after(Key.DirectionRight, Key.DirectionDown, Key.DirectionLeft)

        assertEquals(PageColumn.LEFT, left.column)
        assertEquals(4, left.leftIndex)
    }

    @Test
    fun `Remove takes the row out, moves to the next or previous, and the last returns left`() {
        val onRemove = page("a1", "b1", "gone").after(Key.DirectionRight, Key.DirectionDown, Key.DirectionRight)

        val first = onRemove.press(Key.DirectionCenter)
        assertEquals(chosen("a1", "gone"), first.state.chosen)
        assertEquals(CollectionsEffect.Removed("name b1"), first.effect)
        assertEquals(1, first.state.rightIndex)
        assertEquals(RowButton.MOVE, first.state.button)
        val second = first.state.after(Key.DirectionRight).press(Key.DirectionCenter)
        assertEquals(chosen("a1"), second.state.chosen)
        assertEquals(0, second.state.rightIndex)
        assertEquals(PageColumn.RIGHT, second.state.column)
        val last = second.state.after(Key.DirectionRight).press(Key.DirectionCenter)
        assertEquals(chosen(), last.state.chosen)
        assertEquals(PageColumn.LEFT, last.state.column)
    }

    @Test
    fun `a held OK on Remove takes one row`() {
        val onRemove = page("a1", "b1").after(Key.DirectionRight, Key.DirectionRight)

        assertNull(onRemove.press(Key.DirectionCenter, repeat = 2).effect)
        assertEquals(chosen("a1", "b1"), onRemove.press(Key.DirectionCenter, repeat = 2).state.chosen)
    }

    @Test
    fun `a lifted row is carried, clamped and chosen only when put down`() {
        val lift = page("a1", "b1", "c1").after(Key.DirectionRight).press(Key.DirectionCenter)
        assertNull(lift.effect)

        val down = lift.state.press(Key.DirectionDown)
        assertNull(down.effect)
        assertEquals(chosen("b1", "a1", "c1"), down.state.shown)
        assertEquals(chosen("a1", "b1", "c1"), down.state.chosen)
        val bottom = down.state.after(Key.DirectionDown, Key.DirectionDown, Key.DirectionRight)
        assertEquals(2, bottom.rightIndex)
        assertEquals(RowButton.MOVE, bottom.button)
        assertEquals(chosen("b1", "c1", "a1"), bottom.shown)

        val put = bottom.press(Key.DirectionCenter)
        assertEquals(chosen("b1", "c1", "a1"), put.state.chosen)
        assertNull(put.state.lifted)
    }

    @Test
    fun `a row put back where it was changes nothing`() {
        val put = page("a1", "b1").after(Key.DirectionRight, Key.DirectionCenter, Key.DirectionDown, Key.DirectionUp).press(Key.DirectionCenter)

        assertEquals(chosen("a1", "b1"), put.state.chosen)
        assertNull(put.state.lifted)
    }

    @Test
    fun `back restores the old order`() {
        val back = page("a1", "b1").after(Key.DirectionRight, Key.DirectionCenter, Key.DirectionDown).press(Key.Back)

        assertEquals(chosen("a1", "b1"), back.state.chosen)
        assertEquals(chosen("a1", "b1"), back.state.shown)
        assertEquals(0, back.state.rightIndex)
        assertEquals(PageColumn.RIGHT, back.state.column)
    }

    @Test
    fun `left puts a lifted row down and goes to it on the left`() {
        val lifted = page("a1", "c1").after(Key.DirectionRight, Key.DirectionDown, Key.DirectionCenter, Key.DirectionUp)
        val left = lifted.press(Key.DirectionLeft)

        assertEquals(chosen("c1", "a1"), left.state.chosen)
        assertEquals(PageColumn.LEFT, left.state.column)
        assertEquals(4, left.state.leftIndex)
        assertNull(left.state.lifted)
    }

    @Test
    fun `until the list has loaded only back and left do anything`() {
        listOf(PageLoad.LOADING, PageLoad.FAILED).forEach { load ->
            val waiting = CollectionsPageState(load = load)
            listOf(Key.DirectionUp, Key.DirectionDown, Key.DirectionRight, Key.DirectionCenter).forEach { key ->
                assertEquals(CollectionsStep(waiting), waiting.press(key, repeat = 0))
                assertEquals(CollectionsStep(waiting), waiting.press(key, repeat = 3))
            }
            assertEquals(CollectionsEffect.OpenRail, waiting.press(Key.DirectionLeft).effect)
            assertEquals(CollectionsEffect.LeavePage, waiting.press(Key.Back).effect)
        }
    }

    @Test
    fun `every sequence of four presses keeps the cursor, the choice and the tag sound`() {
        val presses = listOf(Key.DirectionUp, Key.DirectionDown, Key.DirectionLeft, Key.DirectionRight, Key.DirectionCenter, Key.Back)
            .flatMap { listOf(it to 0, it to 3) }
        val starts = listOf(page(), page("a2", "gone"), page("gone", collections = emptyList()))

        fun walk(state: CollectionsPageState, depth: Int) {
            if (depth == 0) return
            presses.forEach { (key, repeat) ->
                val (next, effect) = state.press(key, repeat)
                val trace = "$key x$repeat from $state"
                assertTrue(trace, next.leftIndex in 0..maxOf(0, next.collections.lastIndex))
                assertEquals(trace, next.chosen.distinctBy { it.id }, next.chosen)
                if (next.column == PageColumn.RIGHT) assertTrue(trace, next.rightIndex in next.chosen.indices)
                next.lifted?.let {
                    assertEquals(trace, PageColumn.RIGHT, next.column)
                    assertEquals(trace, next.chosen.toSet(), it.order.toSet())
                }
                val mayChoose = repeat == 0 && (key == Key.DirectionCenter || key == Key.DirectionLeft && state.lifted != null)
                if (!mayChoose) assertEquals(trace, state.chosen, next.chosen)
                assertEquals(trace, next.added != null, next.chosen.size > state.chosen.size || repeat > 0 && next === state && state.added != null)
                if (effect is CollectionsEffect.Removed) assertEquals(trace, state.chosen.size - 1, next.chosen.size)
                walk(next, depth - 1)
            }
        }
        starts.forEach { walk(it, 4) }
    }
}
