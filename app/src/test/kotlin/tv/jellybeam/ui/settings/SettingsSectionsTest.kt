package tv.jellybeam.ui.settings

import org.junit.Assert.assertEquals
import org.junit.Test

/** Pins [settingsSectionOrder]'s section list and order against silent drift. */
class SettingsSectionsTest {

    @Test
    fun `rail order is Home, Appearance, Library, Playback, OSD, Subtitles, Discover, Troubleshooting, About`() {
        // docs/09: Appearance sits directly under Home.
        // docs/14-seerr-discover.md: Discover sits before Troubleshooting/About; its config lives
        // outside the Settings record. docs/21-user-reporting.md §6: Troubleshooting sits between
        // Discover and About.
        assertEquals(
            listOf(
                SettingsSection.HOME,
                SettingsSection.APPEARANCE,
                SettingsSection.LIBRARY,
                SettingsSection.PLAYBACK,
                SettingsSection.OSD,
                SettingsSection.SUBTITLES,
                SettingsSection.DISCOVER,
                SettingsSection.TROUBLESHOOTING,
                SettingsSection.UPDATES,
                SettingsSection.ABOUT,
            ),
            settingsSectionOrder(),
        )
    }

    @Test
    fun `Home is the seed section SettingsScreen focuses on first mount`() {
        assertEquals(SettingsSection.HOME, settingsSectionOrder().first())
    }

    /** docs/09: a scroll range in Appearance lets a swatch move or a preview swap slide the pane. */
    @Test
    fun `Appearance and Updates never scroll the pane, every other section does`() {
        assertEquals(false, paneScrolls(SettingsSection.APPEARANCE))
        assertEquals(false, paneScrolls(SettingsSection.UPDATES))
        SettingsSection.entries.filter { it != SettingsSection.APPEARANCE && it != SettingsSection.UPDATES }
            .forEach { assertEquals(it.name, true, paneScrolls(it)) }
    }
}
