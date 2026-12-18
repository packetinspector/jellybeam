package tv.jellybeam.ui.detail

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** docs/23 Rule 5: three shared text lines per cast card, name up to two, role the rest. */
class CastTextBlockTest {

    @Test
    fun roleTakesTwoLinesUnderAOneLineName() {
        assertEquals(2, castRoleMaxLines(nameLines = 1))
    }

    @Test
    fun roleTakesOneLineUnderATwoLineName() {
        assertEquals(1, castRoleMaxLines(nameLines = 2))
    }

    @Test
    fun blockReservesTwoNameLinesAndOneRoleLine() {
        assertEquals(13.dp * 2 + CAST_ROLE_GAP + 12.dp, castTextBlockHeight(13.dp, 12.dp, showRole = true))
    }

    @Test
    fun blockWithoutRoleReservesOnlyTheTwoNameLines() {
        assertEquals(26.dp, castTextBlockHeight(13.dp, 12.dp, showRole = false))
    }

    @Test
    fun aOneLineNameWithATwoLineRoleFitsTheBlockWhenTheRoleFaceIsSmaller() {
        val name = 13.dp
        val role = 12.dp
        assertTrue(name + CAST_ROLE_GAP + role * 2 <= castTextBlockHeight(name, role, showRole = true))
    }
}
