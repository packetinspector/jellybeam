package tv.jellybeam.ui.focus

import androidx.compose.foundation.focusGroup
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.requireLayoutCoordinates
import androidx.compose.ui.relocation.BringIntoViewModifierNode
import androidx.compose.ui.relocation.bringIntoView

/**
 * docs/32 §1.10 at a zone's edge: a D-pad entry in [enterFrom] lands on [first] rather than the nearest item, and a
 * move in [stop] stays inside (a stopped Left falls through to the drawer).
 */
internal fun Modifier.zoneEdge(
    memory: FocusMemory,
    enterFrom: List<FocusDirection> = emptyList(),
    first: () -> String? = { null },
    stop: List<FocusDirection> = emptyList(),
): Modifier = focusProperties {
    onEnter = { if (requestedFocusDirection in enterFrom) first()?.let(memory::target)?.requestFocus() }
    onExit = { if (requestedFocusDirection in stop) cancelFocusChange() }
}.focusGroup()

/**
 * Widens a focused child's bring-into-view request to this node's width, from its top down to the child's bottom
 * ([downToChild], so a zone's heading stays in view) or to its own bottom (the whole node), so the scroller runs once.
 */
internal fun Modifier.bringZoneIntoView(downToChild: Boolean = true): Modifier = this then BringZoneElement(downToChild)

private data class BringZoneElement(val downToChild: Boolean) : ModifierNodeElement<BringZoneNode>() {
    override fun create() = BringZoneNode(downToChild)

    override fun update(node: BringZoneNode) {
        node.downToChild = downToChild
    }
}

private class BringZoneNode(var downToChild: Boolean) : Modifier.Node(), BringIntoViewModifierNode {
    override suspend fun bringIntoView(childCoordinates: LayoutCoordinates, boundsProvider: () -> Rect?) {
        val zone = requireLayoutCoordinates()
        val bottom = if (downToChild) {
            val child = boundsProvider() ?: return
            zone.localPositionOf(childCoordinates, Offset(0f, child.bottom)).y
        } else {
            zone.size.height.toFloat()
        }
        bringIntoView { Rect(0f, 0f, zone.size.width.toFloat(), bottom) }
    }
}

/**
 * Widens a focused child's bring-into-view request to at least [heightPx] tall from its top, for an item that grows on
 * focus: the scroller then lands on the grown size in one pass instead of a second request after the growth.
 */
internal fun Modifier.bringIntoViewAtLeast(heightPx: Float): Modifier = this then AtLeastElement(heightPx)

/** [rect] in its own coordinates, extended down to at least [heightPx] tall; a taller rect is kept as is. */
internal fun atLeastTall(rect: Rect, heightPx: Float): Rect = rect.copy(bottom = maxOf(rect.bottom, rect.top + heightPx))

private data class AtLeastElement(val heightPx: Float) : ModifierNodeElement<AtLeastNode>() {
    override fun create() = AtLeastNode(heightPx)

    override fun update(node: AtLeastNode) {
        node.heightPx = heightPx
    }
}

private class AtLeastNode(var heightPx: Float) : Modifier.Node(), BringIntoViewModifierNode {
    override suspend fun bringIntoView(childCoordinates: LayoutCoordinates, boundsProvider: () -> Rect?) {
        val own = requireLayoutCoordinates()
        bringIntoView {
            val child = boundsProvider() ?: return@bringIntoView null
            atLeastTall(Rect(own.localPositionOf(childCoordinates, child.topLeft), child.size), heightPx)
        }
    }
}
