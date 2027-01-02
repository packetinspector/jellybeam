package tv.jellybeam.ui.settings.collections

import androidx.compose.ui.input.key.Key
import tv.jellybeam.ui.music.moved
import uniffi.jellybeam_core.HomeCollection
import uniffi.jellybeam_core.HomeCollectionPicker
import uniffi.jellybeam_core.PickableCollection
import uniffi.jellybeam_core.ShelfSource

internal enum class PageLoad { LOADING, FAILED, READY }

internal enum class PageColumn { LEFT, RIGHT }

internal enum class RowButton { MOVE, REMOVE }

internal data class ChosenCollection(val id: String, val name: String)

/** A picked-up row's starting place and the order as carried so far; nothing is saved until it is put down. */
internal data class LiftedRow(val from: Int, val order: List<ChosenCollection>)

/** The Collections page: the left column lists [collections], the right one the [chosen] rows in Home's order. */
internal data class CollectionsPageState(
    val load: PageLoad = PageLoad.LOADING,
    val accountKey: String = "",
    val collections: List<PickableCollection> = emptyList(),
    /** The list can tell a deleted collection from one not synced yet. */
    val complete: Boolean = false,
    val alwaysFirst: List<ShelfSource> = emptyList(),
    val chosen: List<ChosenCollection> = emptyList(),
    val column: PageColumn = PageColumn.LEFT,
    val leftIndex: Int = 0,
    val rightIndex: Int = 0,
    val button: RowButton = RowButton.MOVE,
    val lifted: LiftedRow? = null,
    /** The letter a held key just jumped to; null once the page has hidden it. */
    val jump: String? = null,
    /** The id the last press ticked, for its ADDED tag. */
    val added: String? = null,
) {
    /** The right column as drawn. */
    val shown: List<ChosenCollection> get() = lifted?.order ?: chosen

    fun isDeleted(id: String): Boolean = complete && collections.none { it.id == id }
}

internal sealed interface CollectionsEffect {
    data class Removed(val name: String) : CollectionsEffect
    data object OpenRail : CollectionsEffect
    data object LeavePage : CollectionsEffect
    data object ToastNoneChosen : CollectionsEffect
}

internal data class CollectionsStep(val state: CollectionsPageState, val effect: CollectionsEffect? = null)

private const val JUMP_EVERY_REPEATS = 3
private val OK_KEYS = setOf(Key.DirectionCenter, Key.Enter, Key.NumPadEnter)

/** The page as it opens: this account's [saved] rows, once each under live names, the cursor on the first one the list has. */
internal fun openedPage(picker: HomeCollectionPicker, saved: List<HomeCollection>): CollectionsPageState {
    val liveNames = picker.collections.associate { it.id to it.name }
    val chosen = saved.filter { it.accountKey == picker.accountKey }
        .distinctBy { it.id }
        .map { ChosenCollection(it.id, liveNames[it.id] ?: it.name) }
    val cursor = chosen.firstNotNullOfOrNull { row -> picker.collections.indexOfFirst { it.id == row.id }.takeIf { it >= 0 } }
    return CollectionsPageState(
        load = PageLoad.READY,
        accountKey = picker.accountKey,
        collections = picker.collections,
        complete = picker.complete,
        alwaysFirst = picker.alwaysFirst,
        chosen = chosen,
        leftIndex = cursor ?: 0,
    )
}

/** Every key press on the page; until the list has loaded only Back and Left act. */
internal fun pressCollections(before: CollectionsPageState, key: Key, repeatCount: Int): CollectionsStep {
    // Only Up and Down act while held, so the press that opened the page or reached a button never runs on.
    if (repeatCount > 0 && key != Key.DirectionUp && key != Key.DirectionDown) return CollectionsStep(before)
    val state = before.copy(added = null)
    val lifted = state.lifted
    return when {
        lifted != null -> pressLifted(state, lifted, key)
        key == Key.Back -> CollectionsStep(state, CollectionsEffect.LeavePage)
        state.load != PageLoad.READY ->
            CollectionsStep(state, CollectionsEffect.OpenRail.takeIf { key == Key.DirectionLeft })
        state.column == PageColumn.LEFT -> pressLeftColumn(state, key, repeatCount)
        else -> pressRightColumn(state, key)
    }
}

private fun pressLeftColumn(state: CollectionsPageState, key: Key, repeatCount: Int): CollectionsStep = when {
    key == Key.DirectionUp -> CollectionsStep(stepList(state, -1, repeatCount))
    key == Key.DirectionDown -> CollectionsStep(stepList(state, 1, repeatCount))
    key == Key.DirectionLeft -> CollectionsStep(state, CollectionsEffect.OpenRail)
    key == Key.DirectionRight -> enterRightColumn(state)
    key in OK_KEYS -> toggle(state)
    else -> CollectionsStep(state)
}

private fun pressRightColumn(state: CollectionsPageState, key: Key): CollectionsStep = when {
    key == Key.DirectionUp -> CollectionsStep(toRightRow(state, state.rightIndex - 1))
    key == Key.DirectionDown -> CollectionsStep(toRightRow(state, state.rightIndex + 1))
    key == Key.DirectionRight -> CollectionsStep(state.copy(button = RowButton.REMOVE))
    key == Key.DirectionLeft && state.button == RowButton.REMOVE -> CollectionsStep(state.copy(button = RowButton.MOVE))
    key == Key.DirectionLeft -> CollectionsStep(toLeftColumn(state, state.chosen[state.rightIndex].id))
    key in OK_KEYS && state.button == RowButton.MOVE ->
        CollectionsStep(state.copy(lifted = LiftedRow(state.rightIndex, state.chosen)))
    key in OK_KEYS -> remove(state)
    else -> CollectionsStep(state)
}

private fun pressLifted(state: CollectionsPageState, lifted: LiftedRow, key: Key): CollectionsStep = when {
    key == Key.DirectionUp -> CollectionsStep(carry(state, lifted, -1))
    key == Key.DirectionDown -> CollectionsStep(carry(state, lifted, 1))
    key in OK_KEYS -> CollectionsStep(state.copy(chosen = lifted.order, lifted = null))
    key == Key.DirectionLeft ->
        CollectionsStep(toLeftColumn(state.copy(chosen = lifted.order, lifted = null), lifted.order[state.rightIndex].id))
    key == Key.Back -> CollectionsStep(state.copy(lifted = null, rightIndex = lifted.from))
    else -> CollectionsStep(state)
}

/** A newly reached row starts on Move, so a held direction never leaves Remove under OK. */
private fun toRightRow(state: CollectionsPageState, row: Int): CollectionsPageState =
    state.copy(rightIndex = clampRow(row, state.chosen.size), button = RowButton.MOVE)

private fun clampRow(row: Int, size: Int): Int = row.coerceIn(0, maxOf(size - 1, 0))

private fun stepList(state: CollectionsPageState, delta: Int, repeatCount: Int): CollectionsPageState {
    val jumps = repeatCount > 0 && repeatCount % JUMP_EVERY_REPEATS == 0
    val to = when {
        !jumps -> clampRow(state.leftIndex + delta, state.collections.size)
        delta > 0 -> nextLetterRow(state.collections, state.leftIndex)
        else -> letterStartAbove(state.collections, state.leftIndex)
    }
    // A letter still shown follows the cursor; at the list's end it is not shown again.
    val shows = to != state.leftIndex && (jumps || state.jump != null)
    return state.copy(leftIndex = to, jump = if (shows) state.collections[to].letter else state.jump)
}

/** The first row of the letter after [from]'s; [from] itself in the last letter. */
private fun nextLetterRow(rows: List<PickableCollection>, from: Int): Int =
    (from + 1..rows.lastIndex).firstOrNull { rows[it].letter != rows[from].letter } ?: from

/** The first row of [from]'s letter, or of the letter above when [from] already is that row. */
private fun letterStartAbove(rows: List<PickableCollection>, from: Int): Int {
    if (from == 0) return 0
    var row = if (rows[from - 1].letter == rows[from].letter) from else from - 1
    while (row > 0 && rows[row - 1].letter == rows[row].letter) row--
    return row
}

private fun toggle(state: CollectionsPageState): CollectionsStep {
    val collection = state.collections.getOrNull(state.leftIndex) ?: return CollectionsStep(state)
    val without = state.chosen.filterNot { it.id == collection.id }
    if (without.size < state.chosen.size) return CollectionsStep(state.copy(chosen = without))
    return CollectionsStep(state.copy(chosen = without + ChosenCollection(collection.id, collection.name), added = collection.id))
}

private fun enterRightColumn(state: CollectionsPageState): CollectionsStep {
    if (state.chosen.isEmpty()) return CollectionsStep(state, CollectionsEffect.ToastNoneChosen)
    val id = state.collections.getOrNull(state.leftIndex)?.id
    val row = state.chosen.indexOfFirst { it.id == id }.takeIf { it >= 0 } ?: state.chosen.lastIndex
    return CollectionsStep(state.copy(column = PageColumn.RIGHT, rightIndex = row, button = RowButton.MOVE))
}

/** The left column on [id]; the left cursor stays put when the list no longer has it. */
private fun toLeftColumn(state: CollectionsPageState, id: String): CollectionsPageState = state.copy(
    column = PageColumn.LEFT,
    leftIndex = state.collections.indexOfFirst { it.id == id }.takeIf { it >= 0 } ?: state.leftIndex,
)

private fun remove(state: CollectionsPageState): CollectionsStep {
    val chosen = state.chosen.filterIndexed { row, _ -> row != state.rightIndex }
    return CollectionsStep(
        state.copy(
            chosen = chosen,
            rightIndex = clampRow(state.rightIndex, chosen.size),
            button = RowButton.MOVE,
            column = if (chosen.isEmpty()) PageColumn.LEFT else PageColumn.RIGHT,
        ),
        CollectionsEffect.Removed(state.chosen[state.rightIndex].name),
    )
}

private fun carry(state: CollectionsPageState, lifted: LiftedRow, delta: Int): CollectionsPageState {
    val to = clampRow(state.rightIndex + delta, lifted.order.size)
    return state.copy(rightIndex = to, lifted = lifted.copy(order = moved(lifted.order, state.rightIndex, to)))
}
