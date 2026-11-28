package tv.jellybeam.ui.server

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.keyframes
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import tv.jellybeam.AppForeground
import tv.jellybeam.JellybeamTheme
import tv.jellybeam.R
import tv.jellybeam.ui.focus.requestFocusUntilSuccess
import tv.jellybeam.ui.music.formatTrackTime
import uniffi.jellybeam_core.CoreException
import uniffi.jellybeam_core.LockAttempt
import uniffi.jellybeam_core.LockStep

internal const val MIN_STEPS = 4
internal const val MAX_STEPS = 12
private const val POP_MS = 120
internal const val CUE_MS = 300
internal const val SHAKE_MS = 280
internal const val RESET_MS = 2_000L
internal const val MISS_NOTE_MS = 2_500L
internal const val FAIL_HOLD_MS = 30_000L

/** docs/33 §1: the pad's keys; Back arrives from the BackHandler, never as a key event. */
internal enum class PadKey { Up, Down, Left, Right, Select, Back }

internal sealed interface PadInput {
    data class Edit(val steps: List<LockStep>) : PadInput
    data class Submit(val steps: List<LockStep>) : PadInput
    data object Hint : PadInput
    data object End : PadInput
    data object Options : PadInput
    data object Cancel : PadInput
}

/** The caption a pad shows over its own: an entry that came up short, or one that ended wrong (docs/33 §4). */
internal enum class PadNote { Short, NotIt }

internal sealed interface PadPhase {
    /** A hold lasts until [holdUntilMs]. */
    data class Ready(val holdUntilMs: Long = 0L, val note: PadNote? = null) : PadPhase
    data object Opening : PadPhase
}

/**
 * docs/33 §1, §4: every key decision. A press adds a step (up to 12), Select on an empty pad asks for the options below
 * (every arrow is a pattern step), a held key counts once, input waits out a hold and an opening pattern ignores everything.
 * On the [gate] each press from 4 up is checked, Select ends the entry and Back always leaves, since a deletable press would
 * buy free checks; in the set flow Back removes a press and Select submits from 4 up.
 */
internal fun patternStep(entered: List<LockStep>, key: PadKey, repeat: Boolean, phase: PadPhase, nowMs: Long, gate: Boolean = false): PadInput {
    val ready = phase is PadPhase.Ready && nowMs >= phase.holdUntilMs
    val step = when (key) {
        PadKey.Up -> LockStep.UP
        PadKey.Down -> LockStep.DOWN
        PadKey.Left -> LockStep.LEFT
        PadKey.Right -> LockStep.RIGHT
        else -> null
    }
    return when {
        repeat || phase is PadPhase.Opening -> PadInput.Edit(entered)
        // docs/33 §4: OK before any check ran is the way to the other accounts, since every arrow is a pattern step.
        key == PadKey.Select && (entered.isEmpty() || gate && entered.size < MIN_STEPS) -> PadInput.Options
        key == PadKey.Back && (gate || !ready || entered.isEmpty()) -> PadInput.Cancel
        !ready || (step != null && entered.size >= MAX_STEPS) -> PadInput.Edit(entered)
        step != null -> if (gate && entered.size + 1 >= MIN_STEPS) PadInput.Submit(entered + step) else PadInput.Edit(entered + step)
        key == PadKey.Back -> PadInput.Edit(entered.dropLast(1))
        gate -> PadInput.End
        entered.size >= MIN_STEPS -> PadInput.Submit(entered)
        else -> PadInput.Hint
    }
}

/** [missId] changes on every miss, so one shake plays per miss even when two look alike. */
internal data class PadAttempt(val phase: PadPhase = PadPhase.Ready(), val missId: Int = 0) {
    fun edited() = copy(phase = PadPhase.Ready())

    /** A hint keeps any hold running. */
    fun hinted() = if (phase is PadPhase.Ready) copy(phase = phase.copy(note = PadNote.Short)) else this

    /** A miss holds input for the shake, or the server's wait if longer (docs/33 §4). */
    fun missed(waitMs: Long, nowMs: Long) = PadAttempt(PadPhase.Ready(nowMs + maxOf(waitMs, SHAKE_MS.toLong())), missId + 1)

    /** docs/33 §4: an entry of [size] presses that ended unopened shakes with a note, unheld so no press is lost; a short one hints. */
    fun ended(size: Int) = if (size >= MIN_STEPS) PadAttempt(PadPhase.Ready(note = PadNote.NotIt), missId + 1) else hinted()

    /** docs/33 §3-§4: a check's answer for an entry of [size] presses; null = the entry goes on, as only a wait or a full pad ends it. */
    fun answered(result: LockAttempt, size: Int, nowMs: Long): PadAttempt? = when (result) {
        LockAttempt.Accepted -> copy(phase = PadPhase.Opening)
        is LockAttempt.Waiting -> missed(result.waitMs.toLong(), nowMs)
        is LockAttempt.Rejected -> if (size >= MAX_STEPS) ended(size) else null
    }
}

/**
 * The one attempt machine (docs/33 §1, §3-§4): entry, checks, miss shake, wait, success cue; the gate and the set flow share it.
 * With a [submit] every press from 4 up is checked one at a time in press order, and a success plays its cue before
 * [onAccepted]; without one, [take] decides on the spot (false = a miss) and nothing else shows.
 */
internal class PatternHolder(
    private val scope: CoroutineScope,
    private val submit: (suspend (List<LockStep>) -> LockAttempt)? = null,
    private val take: (List<LockStep>) -> Boolean = { true },
    private val onAccepted: (List<LockStep>) -> Unit = {},
    private val onCancel: () -> Unit = {},
    private val onMissed: () -> Unit = {},
    private val onOptions: () -> Boolean = { false },
    val clock: () -> Long = SystemClock::elapsedRealtime,
) {
    var entered by mutableStateOf<List<LockStep>>(emptyList())
        private set
    var attempt by mutableStateOf(PadAttempt())
        private set

    // The entry a check belongs to; a result from an ended entry never ends or holds the next one.
    private var entry = 0
    private var checks: Job? = null
    // The 2 s pause that ends an entry, or the note's 2.5 s; both run only while the pad is composed.
    private var timer: Job? = null

    fun press(key: PadKey, repeat: Boolean) {
        when (val input = patternStep(entered, key, repeat, attempt.phase, clock(), gate = submit != null)) {
            is PadInput.Edit -> if (input.steps != entered) edit(input.steps)
            is PadInput.Submit -> if (submit != null) {
                edit(input.steps)
                check(submit, input.steps)
            } else {
                entered = input.steps
                if (!take(input.steps)) miss(0L)
            }
            PadInput.Hint -> attempt = attempt.hinted()
            PadInput.End -> end()
            PadInput.Options -> {
                entered = emptyList()
                timer?.cancel()
                if (!onOptions()) attempt = attempt.hinted()
            }
            PadInput.Cancel -> onCancel()
        }
    }

    private fun edit(steps: List<LockStep>) {
        entered = steps
        attempt = attempt.edited()
        if (submit == null) return
        timer?.cancel()
        timer = scope.launch {
            delay(RESET_MS)
            end()
        }
    }

    /** docs/33 §4: ends the gate's entry; its queued checks still answer, and the note shows only if none opened and no press came since. */
    private fun end() {
        val size = entered.size
        entry++
        entered = emptyList()
        timer?.cancel()
        queue { tag -> if (tag == entry && entered.isEmpty()) finish(attempt.ended(size)) }
    }

    private fun finish(next: PadAttempt) {
        entry++
        entered = emptyList()
        attempt = next
        timer?.cancel()
        timer = if ((next.phase as? PadPhase.Ready)?.note != PadNote.NotIt) null else scope.launch {
            delay(MISS_NOTE_MS)
            attempt = attempt.edited()
        }
    }

    /** Runs [work] after everything queued before it, with the entry it was queued in. */
    private fun queue(work: suspend (tag: Int) -> Unit) {
        val tag = entry
        val prior = checks
        checks = scope.launch {
            prior?.join()
            work(tag)
        }
    }

    private fun check(submit: suspend (List<LockStep>) -> LockAttempt, steps: List<LockStep>) = queue { tag ->
        if (attempt.phase == PadPhase.Opening) return@queue
        // docs/33 §3: a failed check fails closed, holding like a wait.
        val result = try { submit(steps) } catch (e: CoreException) { null }
        val next = (if (result == null) attempt.missed(FAIL_HOLD_MS, clock()) else attempt.answered(result, steps.size, clock())) ?: return@queue
        when {
            // docs/33 §4: the right pattern always opens, even after its entry ended.
            next.phase == PadPhase.Opening -> {
                finish(next)
                delay(CUE_MS.toLong())
                onAccepted(steps)
            }
            // An ended entry's late answer never ends or holds an entry already being typed.
            tag == entry || entered.isEmpty() -> finish(next)
        }
    }

    private fun miss(waitMs: Long) {
        attempt = attempt.missed(waitMs, clock())
        scope.launch {
            delay(SHAKE_MS.toLong())
            entered = emptyList()
            onMissed()
        }
    }
}

private fun padKeyOf(key: Key): PadKey? = when (key) {
    Key.DirectionUp -> PadKey.Up
    Key.DirectionDown -> PadKey.Down
    Key.DirectionLeft -> PadKey.Left
    Key.DirectionRight -> PadKey.Right
    Key.DirectionCenter, Key.Enter -> PadKey.Select
    else -> null
}

/**
 * docs/33 §4: the lock mascot, over neutral dots only when setting, since dots on the gate would show the length; feedback
 * never shows which direction was pressed. Pass [submit] and [onAccepted] to check against the core, or [take] to only
 * collect a pattern; [onMissed] runs after a miss's shake and [onOptions] takes Select on an empty pad (true = handled).
 * [caption] shows when no note or wait does.
 */
@Composable
internal fun PatternPad(
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
    submit: (suspend (List<LockStep>) -> LockAttempt)? = null,
    onAccepted: (List<LockStep>) -> Unit = {},
    take: (List<LockStep>) -> Boolean = { true },
    caption: String? = null,
    onMissed: () -> Unit = {},
    onOptions: () -> Boolean = { false },
) {
    val checkNow by rememberUpdatedState(submit)
    val takeNow by rememberUpdatedState(take)
    val acceptedNow by rememberUpdatedState(onAccepted)
    val cancelNow by rememberUpdatedState(onCancel)
    val missedNow by rememberUpdatedState(onMissed)
    val optionsNow by rememberUpdatedState(onOptions)
    val scope = rememberCoroutineScope()
    val holder = remember {
        // Whether the pad checks is fixed for its life; the check's body stays current.
        val check: (suspend (List<LockStep>) -> LockAttempt)? = if (submit == null) null else ({ steps -> checkNow!!(steps) })
        PatternHolder(
            scope = scope,
            submit = check,
            take = { takeNow(it) },
            onAccepted = { acceptedNow(it) },
            onCancel = { cancelNow() },
            onMissed = { missedNow() },
            onOptions = { optionsNow() },
        )
    }
    val requester = remember { FocusRequester() }
    var focused by remember { mutableStateOf(false) }
    var now by remember { mutableLongStateOf(holder.clock()) }
    val phase = holder.attempt.phase
    val missId = holder.attempt.missId
    val opening = phase is PadPhase.Opening

    // The pad is the screen's one entry target (docs/33 §4), placed once on screen and again when the player stops covering it.
    LaunchedEffect(AppForeground.browsing.value) { requestFocusUntilSuccess { requester.requestFocus() } }
    BackHandler { holder.press(PadKey.Back, repeat = false) }
    // The countdown ticks only while a hold is on.
    LaunchedEffect(phase) {
        if (phase is PadPhase.Ready) while (true) {
            now = holder.clock()
            if (now >= phase.holdUntilMs) break
            delay(250)
        }
    }
    val shake = remember { Animatable(0f) }
    LaunchedEffect(missId) {
        if (missId > 0) {
            shake.animateTo(0f, keyframes {
                durationMillis = SHAKE_MS
                for (k in 1..6) (if (k % 2 == 1) 10f else -10f) at k * 40
            })
        }
    }
    // The tilt alternates with the press count and never follows the direction pressed (docs/33 §4).
    val tilt by animateFloatAsState(
        targetValue = when { holder.entered.isEmpty() -> 0f; holder.entered.size % 2 == 1 -> 8f; else -> -8f },
        animationSpec = spring(dampingRatio = 0.6f, stiffness = Spring.StiffnessMedium),
    )
    // Each press kicks the mascot into a squash that springs back, whatever key it was (docs/33 §4).
    val squash = remember { Animatable(0f) }
    LaunchedEffect(holder.entered.size) {
        if (holder.entered.isNotEmpty()) {
            squash.snapTo(1f)
            squash.animateTo(0f, spring(dampingRatio = 0.4f, stiffness = Spring.StiffnessMedium))
        }
    }
    val hop by animateFloatAsState(if (opening) -16f else 0f, spring(dampingRatio = 0.5f, stiffness = Spring.StiffnessMediumLow))
    val ink by animateColorAsState(if (shake.isRunning) JellybeamTheme.Grigio else JellybeamTheme.Panna, tween(POP_MS))
    val line = when {
        // Longer than the shake means a wait; rounded up, so a running wait never reads 0:00.
        phase is PadPhase.Ready && phase.holdUntilMs - now > SHAKE_MS ->
            stringResource(R.string.lock_try_again, formatTrackTime(phase.holdUntilMs - now + 999L))
        phase is PadPhase.Ready && phase.note == PadNote.Short -> stringResource(R.string.lock_hint_short, MIN_STEPS)
        phase is PadPhase.Ready && phase.note == PadNote.NotIt -> stringResource(R.string.lock_not_it)
        else -> caption
    }

    Box(
        modifier = modifier
            .focusRequester(requester)
            .onFocusChanged { focused = it.isFocused }
            .onPreviewKeyEvent { event ->
                val padKey = padKeyOf(event.key) ?: return@onPreviewKeyEvent false
                if (event.type == KeyEventType.KeyDown) holder.press(padKey, event.nativeKeyEvent.repeatCount > 0)
                true
            }
            .focusable(),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Image(
                painter = painterResource(R.drawable.jb_mascot_lock),
                contentDescription = null,
                modifier = Modifier.height(140.dp).graphicsLayer {
                    rotationZ = tilt
                    scaleX = 1f + 0.08f * squash.value
                    scaleY = 1f - 0.08f * squash.value
                    translationX = shake.value.dp.toPx()
                    translationY = hop.dp.toPx()
                    alpha = if (focused) 1f else 0.55f
                },
            )
            if (submit == null) Row(
                modifier = Modifier.height(24.dp).graphicsLayer { translationX = shake.value.dp.toPx() },
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                holder.entered.forEachIndexed { index, _ -> key(index) { PadDot(ink) } }
            }
            Box(Modifier.width(520.dp).height(40.dp), contentAlignment = Alignment.TopCenter) {
                line?.let {
                    BasicText(
                        it,
                        style = TextStyle(fontFamily = JellybeamTheme.Archivo, color = JellybeamTheme.Grigio, fontSize = 14.sp, textAlign = TextAlign.Center),
                    )
                }
            }
        }
    }
}

@Composable
private fun PadDot(color: Color) {
    val pop = remember { Animatable(0f) }
    LaunchedEffect(Unit) { pop.animateTo(1f, spring(dampingRatio = 0.45f, stiffness = Spring.StiffnessMedium)) }
    Box(
        Modifier.size(14.dp)
            .graphicsLayer { scaleX = pop.value; scaleY = pop.value; translationY = (pop.value - 1f) * 6.dp.toPx() }
            .background(color, CircleShape),
    )
}
