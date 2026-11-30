package tv.jellybeam.ui.settings

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import tv.jellybeam.player.TrackChoiceText
import java.util.Locale

/** Pins the one language option list behind the Audio and Subtitle language rows (docs/09). */
class LanguageOptionsTest {

    private fun options(selected: String?, locale: Locale = Locale.ENGLISH) =
        languageOptions(selected, locale) { TrackChoiceText.languageName(it, locale) ?: it }

    private fun names(list: List<String?>, locale: Locale = Locale.ENGLISH) =
        list.drop(1).filterNotNull().map { TrackChoiceText.languageName(it, locale) ?: it }

    @Test
    fun `Any comes first and every code is unique`() {
        val options = options(selected = null)

        assertNull(options.first())
        assertEquals(options.size, options.toSet().size)
        assertTrue("eng" in options && "fre" in options && "jpn" in options)
    }

    @Test
    fun `languages follow Any in alphabetical order of their shown name`() {
        val shown = names(options(selected = null))

        assertEquals("Arabic", shown.first())
        assertEquals("Turkish", shown.last())
        assertEquals(shown.sortedBy { it.lowercase() }, shown)
    }

    @Test
    fun `the order follows the UI language's names`() {
        val german = Locale.GERMAN
        val shown = names(languageOptions(null, german) { TrackChoiceText.languageName(it, german) ?: it }, german)

        // "Englisch" sorts before "Finnisch" in German, "Deutsch" (ger) near the front.
        assertTrue(shown.indexOf("Deutsch") < shown.indexOf("Englisch"))
        assertEquals(shown.sortedWith(java.text.Collator.getInstance(german)), shown)
    }

    @Test
    fun `a selected code outside the list joins so the selection stays visible`() {
        val options = options(selected = "xyz")

        assertTrue("xyz" in options)
        assertEquals(options(selected = null).size + 1, options.size)
    }

    @Test
    fun `a selected code inside the list adds nothing`() {
        assertEquals(options(selected = null), options(selected = "ger"))
    }
}
