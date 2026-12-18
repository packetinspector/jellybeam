package tv.jellybeam.ui.server

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.LocalAccent
import tv.jellybeam.R
import tv.jellybeam.data.identity
import tv.jellybeam.ui.focus.requestFocusUntilSuccess
import tv.jellybeam.ui.nav.accountDrawerLabel
import uniffi.jellybeam_core.AccountIdentity
import uniffi.jellybeam_core.AccountInfo
import uniffi.jellybeam_core.LockStep

private val DestructiveFocus = Color(0xFFD66A57)

/** Dedicated D-pad surface for saved-account management. Selecting a row opens safe account actions
 * first; removal requires a second, confirmation-gated screen. Server URLs and usernames render
 * verbatim, matching the drawer. Any unlocked account can be locked; only [lockAccount], the active account while it is on screen, can drop its lock (docs/33 §1).
 */
@Composable
fun ServerManagementScreen(
    accounts: List<AccountInfo>,
    activeAccountIndex: UInt?,
    removingIndex: UInt?,
    error: String?,
    lockAccount: AccountIdentity?,
    onReauthorize: (UInt) -> Unit,
    onRemove: (UInt) -> Unit,
    onSetLock: (AccountInfo, List<LockStep>) -> Unit,
    onRemoveLock: (AccountInfo) -> Unit,
    onClose: () -> Unit,
    /** docs/07 §5: the drawer's way to add a server, two presses from it. */
    onAddServer: () -> Unit = {},
) {
    var selected by remember { mutableStateOf<AccountInfo?>(null) }
    var sub by remember { mutableStateOf<AccountSub?>(null) }
    // docs/33 §1: the sub-screen that just closed, so the actions list puts focus back on the lock row.
    var closed by remember { mutableStateOf<AccountSub?>(null) }
    val selectedIndex = selectedAccountIndex(accounts, selected)

    fun closeSub() {
        closed = sub
        sub = null
    }

    BackHandler {
        when {
            removingIndex != null -> Unit
            selectedIndex == null -> onClose()
            sub != null -> closeSub()
            else -> selected = null
        }
    }

    Box(
        modifier = Modifier.fillMaxSize().background(JellybeamTheme.Notte),
        contentAlignment = Alignment.Center,
    ) {
        if (selectedIndex == null) {
            ServerList(
                accounts = accounts,
                activeAccountIndex = activeAccountIndex,
                onSelect = { index ->
                    selected = accounts.getOrNull(index.toInt())
                    sub = null
                    closed = null
                },
                onClose = onClose,
                onAddServer = onAddServer,
            )
        } else {
            val account = accounts[selectedIndex.toInt()]
            when (sub) {
                AccountSub.Remove -> RemoveConfirmation(
                    account = account,
                    isActive = selectedIndex == activeAccountIndex,
                    removing = removingIndex != null,
                    error = error,
                    onCancel = ::closeSub,
                    onConfirm = { onRemove(selectedIndex) },
                )
                AccountSub.Lock -> LockSetFlow(
                    account = account,
                    onSet = { steps ->
                        onSetLock(account, steps)
                        // Focus lands on Reauthorize: the lock row may vanish or turn into Remove lock under a habit OK.
                        closed = null
                        sub = null
                    },
                    onCancel = ::closeSub,
                )
                null -> AccountActions(
                    account = account,
                    isActive = selectedIndex == activeAccountIndex,
                    lockRow = !account.locked || account.identity == lockAccount,
                    error = error,
                    initialFocus = closed,
                    onReauthorize = { onReauthorize(selectedIndex) },
                    onLock = { sub = AccountSub.Lock },
                    onRemoveLock = { onRemoveLock(account) },
                    onRemove = { sub = AccountSub.Remove },
                    onCancel = { selected = null },
                )
            }
        }
    }
}

/** The screen over one account's actions: the removal confirmation, or the lock set flow (docs/33 §1). */
private enum class AccountSub { Remove, Lock }

/** Where [account] sits in this list now, matched by server and user; -1 once it is gone. */
internal fun List<AccountInfo>.indexOfAccount(account: AccountInfo): Int =
    indexOfFirst { it.identity == account.identity }

/** The [selected] account's index in [accounts] now, or `null` once it is gone: a removal shifts
 * the list, so a selection held by position would land on the next account, Remove still focused.
 */
internal fun selectedAccountIndex(accounts: List<AccountInfo>, selected: AccountInfo?): UInt? =
    selected?.let(accounts::indexOfAccount)?.takeIf { it >= 0 }?.toUInt()

@Composable
private fun AccountActions(
    account: AccountInfo,
    isActive: Boolean,
    lockRow: Boolean,
    error: String?,
    initialFocus: AccountSub?,
    onReauthorize: () -> Unit,
    onLock: () -> Unit,
    onRemoveLock: () -> Unit,
    onRemove: () -> Unit,
    onCancel: () -> Unit,
) {
    val firstRequester = remember { FocusRequester() }
    LaunchedEffect(Unit) { requestFocusUntilSuccess { firstRequester.requestFocus() } }
    // docs/33 §1: removing a lock needs the account open, so a locked inactive one says how; the row takes focus back from the set flow.
    val entry = { onLockRow: Boolean ->
        if ((initialFocus == AccountSub.Lock && lockRow) == onLockRow) Modifier.focusRequester(firstRequester) else Modifier
    }
    Column(
        modifier = Modifier.width(620.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        ServerHeading(stringResource(R.string.server_account_actions_title), account)
        val switchToRemove = stringResource(R.string.server_lock_switch_to_remove).takeIf { !lockRow && !isActive }
        // A failed lock edit shows in place of the status line.
        (error ?: listOfNotNull(accountStatus(isActive, account.locked), switchToRemove).joinToString(" · ").ifEmpty { null })?.let {
            BasicText(text = it, style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 14.sp))
        }
        ServerAction(
            text = stringResource(R.string.server_reauthorize),
            detail = stringResource(R.string.server_reauthorize_detail),
            modifier = entry(false),
            onClick = onReauthorize,
        )
        if (lockRow) {
            ServerAction(
                text = stringResource(if (account.locked) R.string.server_lock_remove else R.string.server_lock_set),
                modifier = entry(true),
                onClick = if (account.locked) onRemoveLock else onLock,
            )
        }
        ServerAction(
            text = stringResource(R.string.server_remove_confirm),
            destructive = true,
            onClick = onRemove,
        )
        ServerAction(
            text = stringResource(R.string.server_remove_cancel),
            onClick = onCancel,
        )
    }
}

@Composable
private fun ServerList(
    accounts: List<AccountInfo>,
    activeAccountIndex: UInt?,
    onSelect: (UInt) -> Unit,
    onClose: () -> Unit,
    onAddServer: () -> Unit,
) {
    val firstRequester = remember(accounts) { FocusRequester() }
    LaunchedEffect(accounts) { requestFocusUntilSuccess { firstRequester.requestFocus() } }

    Column(
        modifier = Modifier.width(720.dp).verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        ServerHeading(stringResource(R.string.server_management_title))
        BasicText(
            text = stringResource(R.string.server_management_hint),
            style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 14.sp),
        )
        // docs/07 §5: Add server is the first action, where focus lands.
        ServerAction(text = stringResource(R.string.drawer_add_server), modifier = Modifier.focusRequester(firstRequester), onClick = onAddServer)
        AccountRows(accounts, activeAccountIndex, onSelect = onSelect)
        ServerAction(text = stringResource(R.string.server_management_done), onClick = onClose)
    }
}

/** One row per account, name verbatim; the detail says Active and/or Locked. [firstModifier] goes on the first row. */
@Composable
internal fun AccountRows(
    accounts: List<AccountInfo>,
    activeAccountIndex: UInt?,
    firstModifier: Modifier = Modifier,
    onSelect: (UInt) -> Unit,
) {
    accounts.forEachIndexed { index, account ->
        ServerAction(
            text = accountDrawerLabel(account),
            detail = accountStatus(index.toUInt() == activeAccountIndex, account.locked),
            modifier = if (index == 0) firstModifier else Modifier,
            onClick = { onSelect(index.toUInt()) },
        )
    }
}

/** "Active", "Locked" or both; `null` for neither. */
@Composable
private fun accountStatus(active: Boolean, locked: Boolean): String? = listOfNotNull(
    if (active) stringResource(R.string.server_management_active) else null,
    if (locked) stringResource(R.string.server_management_locked) else null,
).joinToString(" · ").ifEmpty { null }

/** docs/33 §1: take a pattern, then take it again, each ended with OK; a mismatch shakes and starts over with a note. */
@Composable
private fun LockSetFlow(account: AccountInfo, onSet: (List<LockStep>) -> Unit, onCancel: () -> Unit) {
    var first by remember { mutableStateOf<List<LockStep>?>(null) }
    var mismatch by remember { mutableStateOf(false) }
    Column(
        modifier = Modifier.width(620.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        ServerHeading(stringResource(if (first == null) R.string.lock_set_enter else R.string.lock_set_confirm), account)
        // A fresh pad per step.
        key(first == null) {
            PatternPad(
                take = { steps ->
                    val expected = first
                    if (expected == null) {
                        first = steps
                        mismatch = false
                    } else if (expected == steps) {
                        onSet(steps)
                    }
                    expected == null || expected == steps
                },
                onCancel = onCancel,
                caption = when {
                    mismatch -> stringResource(R.string.lock_mismatch)
                    first == null -> stringResource(R.string.lock_set_steps, MIN_STEPS, MAX_STEPS)
                    else -> stringResource(R.string.lock_set_repeat)
                },
                onMissed = {
                    first = null
                    mismatch = true
                },
            )
        }
    }
}

/** A screen's title and, under it, the account it acts on, name verbatim. */
@Composable
internal fun ServerHeading(title: String, account: AccountInfo? = null) {
    BasicText(
        text = title,
        style = TextStyle(fontFamily = JellybeamTheme.Archivo, fontWeight = FontWeight.Bold, letterSpacing = (-0.02).em, color = JellybeamTheme.Panna, fontSize = 40.sp),
    )
    account?.let {
        BasicText(
            text = accountDrawerLabel(it),
            style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = LocalAccent.current.accentInk, fontSize = 18.sp),
        )
    }
}

@Composable
private fun RemoveConfirmation(
    account: AccountInfo,
    isActive: Boolean,
    removing: Boolean,
    error: String?,
    onCancel: () -> Unit,
    onConfirm: () -> Unit,
) {
    val cancelRequester = remember { FocusRequester() }
    LaunchedEffect(Unit) { requestFocusUntilSuccess { cancelRequester.requestFocus() } }
    Column(
        modifier = Modifier.width(620.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        ServerHeading(stringResource(R.string.server_remove_title), account)
        BasicText(
            text = stringResource(
                if (isActive) R.string.server_remove_active_warning else R.string.server_remove_warning,
            ),
            style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 15.sp),
        )
        error?.let {
            BasicText(
                text = it,
                style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Panna, fontSize = 14.sp),
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            ServerAction(
                text = stringResource(R.string.server_remove_cancel),
                inert = removing,
                modifier = Modifier.weight(1f).focusRequester(cancelRequester),
                onClick = onCancel,
            )
            ServerAction(
                text = stringResource(if (removing) R.string.server_removing else R.string.server_remove_confirm),
                inert = removing,
                modifier = Modifier.weight(1f),
                destructive = true,
                onClick = onConfirm,
            )
        }
    }
}

/** [inert] keeps a busy action focusable but ignores Select and mutes it (docs/15 §4). */
@Composable
internal fun ServerAction(
    text: String,
    modifier: Modifier = Modifier,
    detail: String? = null,
    inert: Boolean = false,
    destructive: Boolean = false,
    onClick: () -> Unit,
) {
    val interactions = remember { MutableInteractionSource() }
    val focused by interactions.collectIsFocusedAsState()
    val accent = LocalAccent.current
    val background = when {
        focused && destructive -> if (inert) DestructiveFocus.copy(alpha = 0.5f) else DestructiveFocus
        focused -> if (inert) accent.accent.copy(alpha = 0.5f) else accent.accent
        else -> JellybeamTheme.Surface
    }
    val foreground = when {
        focused -> if (destructive) JellybeamTheme.NotteInk else accent.onAccent
        inert -> JellybeamTheme.Grigio
        else -> JellybeamTheme.Panna
    }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(background, RoundedCornerShape(8.dp))
            .border(2.dp, if (focused) background else JellybeamTheme.Hairline, RoundedCornerShape(8.dp))
            .clickable(
                interactionSource = interactions,
                indication = null,
                onClick = { if (!inert) onClick() },
            )
            .padding(horizontal = 18.dp, vertical = 14.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        BasicText(
            text = text,
            style = TextStyle(
                fontFamily = JellybeamTheme.Archivo,
                fontWeight = FontWeight.SemiBold,
                color = foreground,
                fontSize = 16.sp,
            ),
        )
        detail?.let {
            BasicText(
                text = it,
                style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = foreground, fontSize = 13.sp),
            )
        }
    }
}
