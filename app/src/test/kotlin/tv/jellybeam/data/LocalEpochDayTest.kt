package tv.jellybeam.data

import java.time.Instant
import java.time.LocalDate
import java.util.TimeZone
import org.junit.Assert.assertEquals
import org.junit.Test

private fun at(instant: String): Long = Instant.parse(instant).toEpochMilli()

private fun day(date: String): Long = LocalDate.parse(date).toEpochDay()

/** The day that reorders shuffled collection rows is the device's own. */
class LocalEpochDayTest {

    @Test
    fun `a zone behind UTC is still on the previous day`() {
        assertEquals(day("2027-03-09"), localEpochDay(at("2027-03-10T02:00:00Z"), TimeZone.getTimeZone("GMT-05:00")))
    }

    @Test
    fun `a zone ahead of UTC is already on the next day`() {
        assertEquals(day("2027-03-11"), localEpochDay(at("2027-03-10T20:00:00Z"), TimeZone.getTimeZone("GMT+09:00")))
    }

    @Test
    fun `the day changes at local midnight`() {
        val zone = TimeZone.getTimeZone("GMT+05:30")

        assertEquals(day("2027-03-10"), localEpochDay(at("2027-03-10T18:29:59.999Z"), zone))
        assertEquals(day("2027-03-11"), localEpochDay(at("2027-03-10T18:30:00Z"), zone))
    }
}
