package tv.jellybeam.ui.home.classic

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import tv.jellybeam.ui.cards.testCard
import uniffi.jellybeam_core.HomeShelf
import uniffi.jellybeam_core.ResumeArt
import uniffi.jellybeam_core.ShelfSource

private val collection = testCard(id = "col-1", itemType = "BoxSet", name = "the MIXED case (set)")
private val member = testCard(id = "m1")

private fun specs(vararg shelves: HomeShelf) =
    buildShelves(shelves.toList(), "Continue", "Next", "Favorites", ResumeArt.EPISODE) { "Latest in $it" }

/** docs/07 §1: a collection row's title, count, key and "See all" cell. */
class CollectionShelfTest {

    @Test
    fun `a collection shelf counts every title, keeps the server's name and opens the collection`() {
        val spec = specs(HomeShelf(ShelfSource.Collection(card = collection, total = 45u), listOf(member))).single()

        assertEquals("collection:col-1", spec.id)
        assertEquals("the MIXED case (set)", spec.title)
        assertEquals(ShelfKind.POSTER, spec.kind)
        assertEquals(listOf(member), spec.items)
        assertEquals(ShelfSource.Collection(card = collection, total = 45u), spec.collection)
    }

    @Test
    fun `other shelves have no total and no See all cell`() {
        val spec = specs(HomeShelf(ShelfSource.Favorites, listOf(member))).single()

        assertNull(spec.collection)
    }

    @Test
    fun `See all sits one past the last card, only on a row that has it`() {
        val row = ShelfSpec("collection:col-1", "Set", listOf(member), ShelfKind.POSTER, collection = ShelfSource.Collection(collection, 45u))

        assertEquals(0, row.cellIndex("m1"))
        assertEquals(1, row.cellIndex(SEE_ALL_CELL))
        assertEquals(-1, row.cellIndex("gone"))
        assertEquals(-1, row.copy(collection = null).cellIndex(SEE_ALL_CELL))
    }

    @Test
    fun `a See all pushed out of its row is scrolled back like a card`() {
        val key = "shelf:collection:col-1/card:see-all"

        assertEquals(key, keptFocusOutOfView(key) { setOf("m1") })
        assertNull(keptFocusOutOfView(key) { setOf("m1", SEE_ALL_CELL) })
    }
}
