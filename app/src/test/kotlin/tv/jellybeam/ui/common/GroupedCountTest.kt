package tv.jellybeam.ui.common

import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

class GroupedCountTest {

    @Test
    fun `counts group thousands in the given locale`() {
        assertEquals("1,204", groupedCount(1204, Locale.US))
        assertEquals("1.204", groupedCount(1204, Locale.GERMANY))
    }
}
