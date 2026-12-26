package tv.jellybeam.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import kotlinx.coroutines.delay

/**
 * Epoch millis, re-read on each wall-clock minute boundary so a clock never accumulates drift; while [active] is
 * false (by default, on a covered layer) no timer runs and the last value holds, so a hidden screen costs nothing.
 */
@Composable
fun rememberMinuteClock(active: Boolean = LocalLayerShown.current): Long {
    var nowMillis by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(active) {
        while (active) {
            nowMillis = System.currentTimeMillis()
            delay(60_000L - (nowMillis % 60_000L))
        }
    }
    return nowMillis
}
