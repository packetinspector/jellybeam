package tv.jellybeam.ui.common

import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp

/** docs/17 §2: the scope's own `maxWidth` keeps the old density after a display size change, since Compose skips content whose pixels didn't change. */
@Composable
internal fun BoxWithConstraintsScope.liveMaxWidth(): Dp = with(LocalDensity.current) { constraints.maxWidth.toDp() }

/** As [liveMaxWidth], for `maxHeight`. */
@Composable
internal fun BoxWithConstraintsScope.liveMaxHeight(): Dp = with(LocalDensity.current) { constraints.maxHeight.toDp() }
