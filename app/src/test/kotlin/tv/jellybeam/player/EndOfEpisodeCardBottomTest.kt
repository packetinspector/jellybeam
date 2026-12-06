package tv.jellybeam.player

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Test

/** docs/12 §2/§13: where the up-next / still-watching card's bottom edge sits. */
class EndOfEpisodeCardBottomTest {

    @Test
    fun `OSD hidden keeps the card 96dp above the frame, whatever the OSD top`() {
        assertEquals(96.dp, endOfEpisodeCardBottom(osdVisible = false, osdTop = 140.dp, leavePillShown = false))
        assertEquals(96.dp, endOfEpisodeCardBottom(osdVisible = false, osdTop = 171.dp, leavePillShown = true))
    }

    @Test
    fun `OSD shown puts the card 24dp above the OSD top, closing the gap to the transport`() {
        assertEquals(164.dp, endOfEpisodeCardBottom(osdVisible = true, osdTop = 140.dp, leavePillShown = false))
        assertEquals(144.dp, endOfEpisodeCardBottom(osdVisible = true, osdTop = 120.dp, leavePillShown = false))
    }

    @Test
    fun `a block taller than the datum (group helper line) lifts the card with it`() {
        assertEquals(195.dp, endOfEpisodeCardBottom(osdVisible = true, osdTop = 171.dp, leavePillShown = false))
    }

    @Test
    fun `the group Leave pill keeps its slot above the block and the card clears it`() {
        assertEquals(267.dp, endOfEpisodeCardBottom(osdVisible = true, osdTop = 171.dp, leavePillShown = true))
    }
}
