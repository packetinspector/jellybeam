package tv.jellybeam

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import org.w3c.dom.Element

/** docs/17 §3: a display or text size change must not recreate an Activity, which would end playback or lose the page. */
class ActivityConfigChangesTest {
    private val display = setOf("screenSize", "smallestScreenSize", "screenLayout", "orientation", "density", "fontScale", "uiMode", "colorMode")

    private fun handled(activity: String): Set<String> {
        val nodes = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File("src/main/AndroidManifest.xml")).getElementsByTagName("activity")
        val element = (0 until nodes.length).map { nodes.item(it) as Element }.single { it.getAttribute("android:name") == activity }
        return element.getAttribute("android:configChanges").split("|").toSet()
    }

    @Test
    fun `the browsing pages survive a display change`() = assertEquals(emptySet<String>(), display - handled(".MainActivity"))

    @Test
    fun `playback survives a display or language change`() =
        assertEquals(emptySet<String>(), display + "locale" + "layoutDirection" - handled(".player.PlaybackActivity"))

    /** docs/17 §2: BoxWithConstraints' own Dp sizes stay one display change behind; `liveMaxWidth` / `liveMaxHeight` don't. */
    @Test
    fun `no layout reads a size that a display change leaves stale`() {
        val bare = Regex("""(?<![.\w`])max(Width|Height)\b(?!\s*[=:])""")
        val offenders = File("src/main/kotlin").walk().filter { it.extension == "kt" }.filter { file ->
            val text = file.readText()
            "BoxWithConstraints" in text && bare.containsMatchIn(text)
        }
        assertEquals(emptyList<String>(), offenders.map { it.name }.toList())
    }
}
