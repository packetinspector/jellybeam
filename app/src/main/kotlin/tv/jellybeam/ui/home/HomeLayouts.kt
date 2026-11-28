package tv.jellybeam.ui.home

import androidx.compose.runtime.Composable
import tv.jellybeam.nav.Screen
import tv.jellybeam.ui.home.classic.ClassicLayout
import tv.jellybeam.ui.home.quickview.QuickViewLayout
import uniffi.jellybeam_core.Card
import uniffi.jellybeam_core.HomeLayout

/** docs/25 §5.3: what the host hands every layout; the same obligations Classic meets. A data
 * class, so an equal set of args lets Compose skip the layout when the root recomposes.
 */
data class HomeHostArgs(
    val onOpenDetail: (Card) -> Unit,
    val isTop: Boolean,
    /** Opens another screen from inside a layout (docs/25 §5.3); Classic opens none. */
    val onNavigate: (Screen) -> Unit,
)

/** docs/25 §5.2: a layout's single entry point on the UI side. */
interface HomeLayoutSpec {
    @Composable
    fun Screen(args: HomeHostArgs)
}

/** docs/25 §5.2: the only place that names every layout. An arm that doesn't run never loads
 * its layout's classes.
 */
val HomeLayout.spec: HomeLayoutSpec
    get() = when (this) {
        HomeLayout.CLASSIC -> ClassicLayout
        HomeLayout.QUICK_VIEW -> QuickViewLayout
    }
