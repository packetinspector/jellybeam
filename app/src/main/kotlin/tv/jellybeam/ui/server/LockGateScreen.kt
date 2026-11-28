package tv.jellybeam.ui.server

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.R
import uniffi.jellybeam_core.AccountInfo
import uniffi.jellybeam_core.LockAttempt
import uniffi.jellybeam_core.LockStep

/**
 * docs/33 §4: the screen a locked [account] shows until its pattern is entered. Back always leaves ([onBack]),
 * mid-entry and during a wait included. Select on the empty pad moves down to the other accounts and Manage servers, since every arrow
 * is a pattern step. The account name renders verbatim.
 */
@Composable
fun LockGateScreen(
    account: AccountInfo,
    others: List<AccountInfo>,
    submit: suspend (List<LockStep>) -> LockAttempt,
    onAccepted: () -> Unit,
    onPickOther: (AccountInfo) -> Unit,
    onManageServers: () -> Unit,
    onBack: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    Box(Modifier.fillMaxSize().background(JellybeamTheme.Notte), contentAlignment = Alignment.Center) {
        Column(
            modifier = Modifier.width(620.dp).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            ServerHeading(stringResource(R.string.server_management_locked), account)
            PatternPad(
                submit = submit,
                onAccepted = { onAccepted() },
                onCancel = onBack,
                caption = stringResource(R.string.lock_gate_prompt),
                onOptions = { focusManager.moveFocus(FocusDirection.Down) },
            )
            if (others.isNotEmpty()) {
                BasicText(
                    text = stringResource(R.string.lock_gate_other_servers),
                    style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 14.sp),
                )
                AccountRows(others, activeAccountIndex = null) { onPickOther(others[it.toInt()]) }
            }
            ServerAction(text = stringResource(R.string.drawer_manage_servers), onClick = onManageServers)
        }
    }
}
