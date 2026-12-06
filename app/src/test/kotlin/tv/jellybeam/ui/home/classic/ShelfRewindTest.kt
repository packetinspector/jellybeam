package tv.jellybeam.ui.home.classic

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** docs/07 §1: which shelves a refresh rewinds to their start. */
class ShelfRewindTest {

    @Test
    fun a_new_head_rewinds_an_unfocused_shelf() {
        assertEquals(listOf("latest:v1"), shelvesToRewind(mapOf("latest:v1" to "a"), mapOf("latest:v1" to "n"), null, keptAtStart = false))
    }

    @Test
    fun a_scrolled_shelf_holding_focus_is_never_moved() {
        assertEquals(emptyList<String>(), shelvesToRewind(mapOf("latest:v1" to "a"), mapOf("latest:v1" to "n"), "latest:v1", keptAtStart = false))
    }

    @Test
    fun the_focused_shelf_at_its_start_rewinds_so_new_cards_show() {
        assertEquals(listOf("latest:v1"), shelvesToRewind(mapOf("latest:v1" to "a"), mapOf("latest:v1" to "n"), "latest:v1", keptAtStart = true))
    }

    @Test
    fun an_unchanged_head_leaves_the_shelf_where_it_is() {
        assertEquals(emptyList<String>(), shelvesToRewind(mapOf("resume" to "a"), mapOf("resume" to "a"), "resume", keptAtStart = true))
    }

    @Test
    fun a_reorder_or_removed_head_rewinds_too() {
        val seen = mapOf("resume" to "a", "next-up" to "x")
        val now = mapOf("resume" to "b", "next-up" to null)
        assertEquals(listOf("resume", "next-up"), shelvesToRewind(seen, now, "latest:v1", keptAtStart = false))
    }

    @Test
    fun a_first_seen_shelf_is_left_alone() {
        assertEquals(emptyList<String>(), shelvesToRewind(emptyMap(), mapOf("favorites" to "a"), "favorites", keptAtStart = true))
    }

    /**
     * #60 sequence on the focused row: `firstVisible` stands in for the keyed LazyRow, which keeps its
     * first visible key across an insert and shows the head again after a rewind.
     */
    @Test
    fun arrivals_in_front_of_focus_rewind_while_the_row_is_at_its_start() {
        val seen = HashMap<String, String?>()
        var firstVisible: String? = null
        fun refresh(head: String): List<String> {
            val heads = mapOf("latest:v1" to head)
            val atStart = firstVisible != null && firstVisible == seen["latest:v1"]
            val rewound = shelvesToRewind(seen, heads, "latest:v1", atStart)
            seen.putAll(heads)
            if (firstVisible == null || "latest:v1" in rewound) firstVisible = head
            return rewound
        }
        assertEquals(emptyList<String>(), refresh("a"))
        assertEquals(listOf("latest:v1"), refresh("n1"))
        assertEquals(listOf("latest:v1"), refresh("n2"))
        firstVisible = "n1" // D-pad scrolled the row one card right
        assertEquals(emptyList<String>(), refresh("n3"))
        assertEquals(emptyList<String>(), refresh("n4"))
    }

    /** #60 on device: the inserted card peeks into the start padding at a negative offset. */
    @Test
    fun a_row_is_at_its_start_while_its_old_head_sits_at_or_past_the_edge() {
        assertEquals(true, rowAtStart(listOf("a" to 0, "b" to 360), "a"))
        assertEquals(true, rowAtStart(listOf("n" to -360, "a" to 0, "b" to 360), "a"))
        assertEquals(false, rowAtStart(listOf("a" to -360, "b" to 0), "a"))
        assertEquals(false, rowAtStart(listOf("c" to 0, "d" to 360), "a"))
        assertEquals(false, rowAtStart(listOf("a" to 0), null))
    }

    @Test
    fun shelf_id_comes_out_of_a_card_key_only() {
        assertEquals("latest:v1", shelfIdOf("shelf:latest:v1/card:c9"))
        assertNull(shelfIdOf("hero:resume"))
        assertNull(shelfIdOf(null))
    }
}
