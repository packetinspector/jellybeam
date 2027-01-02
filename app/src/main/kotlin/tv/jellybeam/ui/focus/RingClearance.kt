package tv.jellybeam.ui.focus

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.gestures.BringIntoViewSpec
import kotlin.math.abs

/**
 * Compose's default bring-into-view distance with the item grown by [margin] on both sides, so a
 * focus ring drawn outside the item scrolls fully into view instead of being cut at the viewport
 * edge (docs/15 §0.3). An item that cannot fit with its margin keeps the plain rule.
 */
internal fun ringClearScrollDistance(offset: Float, size: Float, containerSize: Float, margin: Float): Float {
    val m = if (size + 2 * margin <= containerSize) margin else 0f
    val leading = offset - m
    val trailing = offset + size + m
    return when {
        leading >= 0f && trailing <= containerSize -> 0f
        leading < 0f && trailing > containerSize -> 0f
        abs(leading) < abs(trailing - containerSize) -> leading
        else -> trailing - containerSize
    }
}

/** A [BringIntoViewSpec] applying [ringClearScrollDistance] with [marginPx]. */
@OptIn(ExperimentalFoundationApi::class)
internal fun ringClearBringIntoViewSpec(marginPx: Float): BringIntoViewSpec = object : BringIntoViewSpec {
    override fun calculateScrollDistance(offset: Float, size: Float, containerSize: Float): Float =
        ringClearScrollDistance(offset, size, containerSize, marginPx)
}

/**
 * docs/32 §1.8: pixels to scroll so the cursor row sits whole inside the list and clear of its [padding] (a row half
 * under the footer counts as hidden); null when the row isn't laid out, so the caller jumps to it.
 */
internal fun chooserScrollBy(rowOffset: Int?, rowSize: Int, viewportStart: Int, viewportEnd: Int, padding: Int): Float? {
    rowOffset ?: return null
    return ringClearScrollDistance((rowOffset - viewportStart).toFloat(), rowSize.toFloat(), (viewportEnd - viewportStart).toFloat(), padding.toFloat())
}
