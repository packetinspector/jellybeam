package tv.jellybeam.ui.nav

import tv.jellybeam.AccentSchemes
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.nav.Screen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.jellybeam_core.AccountInfo
import uniffi.jellybeam_core.ViewKind
import uniffi.jellybeam_core.ViewSnapshot

/**
 * Pure-logic coverage for the helpers [NavDrawerHost] extracted from its
 * @Composable body for JVM testability. Drawer animation, D-pad focus and row
 * clicks need a real device; this module has no Compose UI test harness.
 */
class NavDrawerHostTest {

    // ---- drawerRowPaint (docs/07 §5: rest ink on the panel, on-accent on the fill) ----

    @Test
    fun `row paint is the rest ink on the panel and on-accent on the fill, for every accent`() {
        for (accent in AccentSchemes) {
            val rest = drawerRowPaint(focused = false, JellybeamTheme.Panna2, accent)
            assertEquals(JellybeamTheme.Panna2, rest.ink)
            assertEquals(accent.accentInk, rest.endDot)
            val focused = drawerRowPaint(focused = true, JellybeamTheme.Panna2, accent)
            assertEquals(accent.onAccent, focused.ink)
            assertEquals(accent.onAccentMuted, focused.subInk)
            assertEquals(accent.onAccent, focused.endDot)
        }
    }

    // ---- accountDrawerLabel (CLAUDE.md: server-configured names/URLs are shown verbatim) ----

    @Test
    fun `account label is user at the server's configured name`() {
        val account = AccountInfo(serverUrl = "https://media.example.test", userId = "user-1", userName = "Example User", serverName = "Den Server")
        assertEquals("Example User@Den Server", accountDrawerLabel(account))
    }

    @Test
    fun `account label falls back to the host, never the scheme, before the name is known`() {
        val account = AccountInfo(serverUrl = "https://media.example.test:8920/jellyfin", userId = "user-1", userName = "Example User", serverName = null)
        assertEquals("Example User@media.example.test:8920", accountDrawerLabel(account))
    }

    @Test
    fun `account label does not trim or reformat unusual values`() {
        // Locks accountDrawerLabel against adding trim/normalize behavior.
        val account = AccountInfo(serverUrl = "https://mixed-case.example.test", userId = "user-2", userName = " Ünïcode User ", serverName = " Ünïcode Server ")
        assertEquals(" Ünïcode User @ Ünïcode Server ", accountDrawerLabel(account))
    }

    // ---- shouldSwitchServer ------------------------------------------------

    @Test
    fun `should switch server is false for the already active row`() {
        assertFalse(shouldSwitchServer(index = 1, activeAccountIndex = 1u))
    }

    @Test
    fun `should switch server is true for a non active row`() {
        assertTrue(shouldSwitchServer(index = 0, activeAccountIndex = 1u))
    }

    @Test
    fun `should switch server is true when nothing is known active yet`() {
        assertTrue(shouldSwitchServer(index = 0, activeAccountIndex = null))
    }

    // ---- matchesCurrentScreen -----------------------------------------------

    @Test
    fun `matches current screen is true for identical singleton screens`() {
        assertTrue(matchesCurrentScreen(Screen.Home, Screen.Home))
    }

    @Test
    fun `matches current screen is false for different singleton screens`() {
        assertFalse(matchesCurrentScreen(Screen.Home, Screen.Search))
    }

    @Test
    fun `matches current screen compares libraries by id not full snapshot`() {
        val moviesV1 = ViewSnapshot(id = "movies", name = "Movies", kind = ViewKind.LIBRARY)
        val moviesV2 = ViewSnapshot(id = "movies", name = "Movies (renamed on server)", kind = ViewKind.LIBRARY)
        val shows = ViewSnapshot(id = "shows", name = "Shows", kind = ViewKind.LIBRARY)

        assertTrue(matchesCurrentScreen(Screen.Library(moviesV1), Screen.Library(moviesV2)))
        assertFalse(matchesCurrentScreen(Screen.Library(moviesV1), Screen.Library(shows)))
        assertFalse(matchesCurrentScreen(Screen.Library(moviesV1), Screen.Home))
    }

    @Test
    fun `matches current screen is true only when Discover home itself is current`() {
        // docs/14-seerr-discover.md: the Discover row's current-dot shows only on the Discover home
        // screen, not its sub-screens.
        assertTrue(matchesCurrentScreen(Screen.Discover, Screen.Discover))
        assertFalse(matchesCurrentScreen(Screen.Discover, Screen.DiscoverRequests))
        assertFalse(matchesCurrentScreen(Screen.Discover, Screen.Home))
    }

    // ---- fold (docs/07 §5: up to four libraries all show; more show three plus the fold row) ----

    private fun row(label: String, header: String? = null, isCurrent: Boolean = false, divider: Boolean = false) =
        DrawerEntry(label, glyph = {}, isCurrent = isCurrent, header = header, divider = divider) {}

    private val top = listOf(row("Home"), row("QuickView"), row("Favorites"))
    private val more = listOf(row("Discover", divider = true), row("Search"), row("Watch together"), row("Settings"))
    private val servers = listOf(row("a@One", header = "Servers"), row("b@Two"), row("c@Three"), row("Manage servers"))
    private val foldRow = DrawerEntry("N more libraries", glyph = {}, isCurrent = false, closes = false) {}
    private val fewerRow = DrawerEntry("Show fewer", glyph = {}, isCurrent = false, closes = false) {}

    private fun libraries(count: Int, currentAt: Int = -1) = List(count) { row("Library $it", isCurrent = it == currentAt) }

    private fun build(libs: List<DrawerEntry>, fit: Int, expanded: Boolean) =
        drawerEntries(top, libs, more, servers, librariesHeader = "Libraries", fit = fit, expanded = expanded, foldRow = foldRow, fewerRow = fewerRow)

    private val fit = DRAWER_LIBRARY_FIT

    @Test
    fun `five libraries show three then the fold row`() {
        assertEquals(3, visibleLibraryCount(5, fit, expanded = false))
        val labels = build(libraries(5), fit, expanded = false).map { it.label }
        assertEquals(listOf("Library 0", "Library 1", "Library 2", "N more libraries", "Discover"), labels.subList(3, 8))
    }

    @Test
    fun `four libraries all show with no fold row`() {
        assertEquals(4, visibleLibraryCount(4, fit, expanded = false))
        assertFalse(build(libraries(4), fit, expanded = false).any { !it.closes })
    }

    @Test
    fun `three libraries, the typical Movies TV and Music, all show`() {
        assertEquals(3, visibleLibraryCount(3, fit, expanded = false))
    }

    @Test
    fun `the divider still opens the group after the libraries with no fold row`() {
        assertTrue(build(libraries(4), fit, expanded = false).single { it.label == "Discover" }.divider)
    }

    @Test
    fun `libraries equal to fit show all with no fold row`() {
        assertEquals(7, visibleLibraryCount(7, 7, expanded = false))
        assertEquals(top.size + 7 + more.size + servers.size, build(libraries(7), fit = 7, expanded = false).size)
    }

    @Test
    fun `expanded with libraries that fit shows all and no Show fewer row`() {
        assertEquals(3, visibleLibraryCount(3, 5, expanded = true))
        assertFalse(build(libraries(3), fit = 5, expanded = true).any { it.label == "Show fewer" })
    }

    @Test
    fun `expanded past fit shows every library in order then Show fewer`() {
        val labels = build(libraries(6), fit = 4, expanded = true).map { it.label }
        assertEquals(libraries(6).map { it.label } + "Show fewer", labels.subList(top.size, top.size + 7))
    }

    @Test
    fun `fold row carries the current mark only when the current library is hidden`() {
        val hidden = build(libraries(8, currentAt = 6), fit = 4, expanded = false)
        assertTrue(hidden.single { it.label == "N more libraries" }.isCurrent)
        assertEquals(top.size + 3, hidden.indexOfFirst { it.isCurrent })
        val shown = build(libraries(8, currentAt = 1), fit = 4, expanded = false)
        assertFalse(shown.single { it.label == "N more libraries" }.isCurrent)
    }

    @Test
    fun `fold and Show fewer rows keep the drawer open, every other row closes it`() {
        val collapsed = build(libraries(8), fit = 4, expanded = false)
        val expanded = build(libraries(8), fit = 4, expanded = true)
        assertEquals(listOf("N more libraries"), collapsed.filterNot { it.closes }.map { it.label })
        assertEquals(listOf("Show fewer"), expanded.filterNot { it.closes }.map { it.label })
    }

    @Test
    fun `Favorites stays in the top group and the Libraries header opens the first library`() {
        val entries = build(libraries(3), fit = 5, expanded = false)
        assertEquals(null, entries.single { it.label == "Favorites" }.header)
        assertEquals("Libraries", entries[top.size].header)
        assertEquals(listOf("Libraries", "Servers"), entries.mapNotNull { it.header })
    }

    @Test
    fun `no Libraries header without real libraries`() {
        val entries = build(emptyList(), fit = 5, expanded = false)
        assertEquals(listOf("Servers"), entries.mapNotNull { it.header })
    }

    @Test
    fun `item order is unchanged in every fold state`() {
        val plain = (top + libraries(8) + more + servers).map { it.label }
        for (fit in listOf(0, 4, 8, 20)) for (expanded in listOf(false, true)) {
            val labels = build(libraries(8), fit, expanded).map { it.label }.filterNot { it == "N more libraries" || it == "Show fewer" }
            assertEquals(plain.filter { it in labels }, labels)
        }
    }

    // ---- drawerOpenFocus (docs/07 §5: page row, else Now playing, else the first row; never a server) ----

    private val connected = listOf(row("a@One", header = "Servers", isCurrent = true), row("b@Two"), row("Manage servers"))
    private val playing = DrawerEntry("Now playing", glyph = {}, isCurrent = false, subline = "Track — Artist") {}

    private fun opens(libs: List<DrawerEntry>, nowPlaying: DrawerEntry?, topRows: List<DrawerEntry> = top): Pair<List<DrawerEntry>, Int> {
        val t = if (nowPlaying != null) topRows.take(2) + nowPlaying + topRows.drop(2) else topRows
        val entries = drawerEntries(t, libs, more, connected, "Libraries", fit, expanded = false, foldRow = foldRow, fewerRow = fewerRow)
        return entries to drawerOpenFocus(entries, connected.size, nowPlaying)
    }

    @Test
    fun `on the current library the drawer opens on that library even while music plays`() {
        val (entries, focus) = opens(libraries(3, currentAt = 2), playing)
        assertEquals("Library 2", entries[focus].label)
    }

    @Test
    fun `on a page with no row of its own while music plays the drawer opens on Now playing, not the connected server`() {
        val (entries, focus) = opens(libraries(3), playing)
        assertEquals("Now playing", entries[focus].label)
    }

    @Test
    fun `on a page with no row and nothing playing the drawer opens on the first row, not the connected server`() {
        val (entries, focus) = opens(libraries(3), nowPlaying = null)
        assertEquals("Home", entries[focus].label)
    }

    @Test
    fun `a current library hidden in the fold opens the drawer on the fold row`() {
        val (entries, focus) = opens(libraries(6, currentAt = 5), playing)
        assertEquals("N more libraries", entries[focus].label)
    }

    // ---- libraryGlyphKey (spec §5.1: the icon follows collectionType, never the name) ----

    @Test
    fun `library glyph follows collectionType and anything else is a folder`() {
        val expected = mapOf(
            "movies" to LibraryGlyph.MOVIES, "tvshows" to LibraryGlyph.TV_SHOWS, "boxsets" to LibraryGlyph.BOX_SETS,
            "music" to LibraryGlyph.MUSIC, "musicvideos" to LibraryGlyph.MUSIC_VIDEOS, "homevideos" to LibraryGlyph.HOME_VIDEOS,
            "books" to LibraryGlyph.BOOKS, "mixed" to LibraryGlyph.FOLDER, null to LibraryGlyph.FOLDER, "weird" to LibraryGlyph.FOLDER,
        )
        expected.forEach { (type, glyph) -> assertEquals("collectionType $type", glyph, libraryGlyphKey(type)) }
    }

    // ---- refocusIndex (docs/07 §5) -------------------------------------------

    @Test
    fun `a focused row removed from the end refocuses the new last row`() {
        assertEquals(17, refocusIndex(lastFocused = 18, size = 18))
    }

    @Test
    fun `a focused row still in range keeps its slot`() {
        assertEquals(5, refocusIndex(lastFocused = 5, size = 18))
    }

    @Test
    fun `no refocus when nothing was focused or the list is empty`() {
        assertEquals(null, refocusIndex(lastFocused = -1, size = 18))
        assertEquals(null, refocusIndex(lastFocused = 3, size = 0))
    }
}
