package tv.jellybeam.ui.common

import androidx.compose.runtime.compositionLocalOf

/** docs/15 §4: `false` under a retained layer whose draw is skipped, so what only moves for a viewer can stop; `true` outside the stack. */
val LocalLayerShown = compositionLocalOf { true }
