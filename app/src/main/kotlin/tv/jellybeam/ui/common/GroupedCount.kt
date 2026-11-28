package tv.jellybeam.ui.common

import java.text.NumberFormat
import java.util.Locale
import tv.jellybeam.i18n.AppLocale

/** A count with the locale's grouping, "1,186". */
internal fun groupedCount(n: Long, locale: Locale = AppLocale.format): String = NumberFormat.getIntegerInstance(locale).format(n)
