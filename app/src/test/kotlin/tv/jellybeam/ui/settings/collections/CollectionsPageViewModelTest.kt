package tv.jellybeam.ui.settings.collections

import androidx.compose.ui.input.key.Key
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import tv.jellybeam.MainDispatcherRule
import tv.jellybeam.data.FakeCoreGateway
import tv.jellybeam.data.SettingsStore
import tv.jellybeam.data.defaultTestSettings
import tv.jellybeam.ui.cards.testCard
import uniffi.jellybeam_core.HomeCollection
import uniffi.jellybeam_core.HomeCollectionPicker
import uniffi.jellybeam_core.PickableCollection
import uniffi.jellybeam_core.SortOrder

private const val ME = "acct-test"
private val theirs = HomeCollection("acct-other", "x1", "Their set")

private val loaded = HomeCollectionPicker(
    accountKey = ME,
    collections = listOf(
        PickableCollection(id = "a1", name = "Alpha", letter = "A", count = 2u),
        PickableCollection(id = "b1", name = "Beta", letter = "B", count = 0u),
    ),
    complete = true,
    alwaysFirst = emptyList(),
)

private fun gateway(vararg saved: HomeCollection, children: List<String> = emptyList()) = FakeCoreGateway(
    settings = defaultTestSettings().copy(homeCollections = saved.toList()),
    childrenByParent = mapOf("a1" to children.map { testCard(id = it) }),
).apply {
    homeCollectionPickerValue = loaded
}

@OptIn(ExperimentalCoroutinesApi::class)
class CollectionsPageViewModelTest {
    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    private fun TestScope.viewModel(gateway: FakeCoreGateway) = CollectionsPageViewModel(gateway, SettingsStore(gateway, backgroundScope))

    @Test
    fun `the list is read once for each open of the page, never before`() = runTest {
        val gateway = gateway(HomeCollection(ME, "b1", "Old name"))
        val vm = viewModel(gateway)
        assertEquals(0, gateway.homeCollectionPickerCalls)

        vm.open()

        assertEquals(1, gateway.homeCollectionPickerCalls)
        assertEquals(PageLoad.READY, vm.state.value.load)
        assertEquals(listOf(ChosenCollection("b1", "Beta")), vm.state.value.chosen)
        assertEquals(1, vm.state.value.leftIndex)
        vm.press(Key.DirectionUp, 0)
        assertEquals(1, gateway.homeCollectionPickerCalls)
    }

    @Test
    fun `a tick writes this account's rows at once and leaves other accounts' alone`() = runTest {
        val gateway = gateway(theirs, HomeCollection(ME, "a1", "Alpha"))
        val vm = viewModel(gateway)
        vm.open()

        vm.press(Key.DirectionDown, 0)
        assertNull(vm.press(Key.DirectionCenter, 0))

        assertEquals(
            listOf(theirs, HomeCollection(ME, "a1", "Alpha"), HomeCollection(ME, "b1", "Beta")),
            gateway.setSettingsCalls.single().homeCollections,
        )
    }

    @Test
    fun `a moved row is written once, and a cancelled move not at all`() = runTest {
        val gateway = gateway(HomeCollection(ME, "a1", "Alpha"), HomeCollection(ME, "b1", "Beta"))
        val vm = viewModel(gateway)
        vm.open()

        listOf(Key.DirectionRight, Key.DirectionCenter, Key.DirectionDown, Key.Back).forEach { vm.press(it, 0) }
        assertEquals(0, gateway.setSettingsCalls.size)
        listOf(Key.DirectionCenter, Key.DirectionDown, Key.DirectionCenter).forEach { vm.press(it, 0) }

        assertEquals(listOf("b1", "a1"), gateway.setSettingsCalls.single().homeCollections.map { it.id })
    }

    @Test
    fun `OK and right before the list has loaded do nothing and write nothing`() = runTest {
        val gateway = gateway(HomeCollection(ME, "a1", "Alpha"))
        gateway.homeCollectionPickerGate = CompletableDeferred()
        val vm = viewModel(gateway)
        vm.open()

        assertNull(vm.press(Key.DirectionCenter, 0))
        assertNull(vm.press(Key.DirectionRight, 0))
        assertEquals(CollectionsEffect.OpenRail, vm.press(Key.DirectionLeft, 0))
        assertEquals(PageLoad.LOADING, vm.state.value.load)
        assertEquals(0, gateway.setSettingsCalls.size)
    }

    @Test
    fun `a list that cannot be read shows as failed and writes nothing`() = runTest {
        val gateway = gateway().apply { homeCollectionPickerValue = null }
        val vm = viewModel(gateway)
        vm.open()

        vm.press(Key.DirectionCenter, 0)

        assertEquals(PageLoad.FAILED, vm.state.value.load)
        assertEquals(0, gateway.setSettingsCalls.size)
    }

    @Test
    fun `a newer open drops the read still running for the older one`() = runTest {
        val gateway = gateway()
        val older = CompletableDeferred<Unit>()
        gateway.homeCollectionPickerGate = older
        val vm = viewModel(gateway)
        vm.open()
        gateway.homeCollectionPickerGate = null
        gateway.homeCollectionPickerValue = loaded.copy(complete = false)
        vm.open()

        older.complete(Unit)

        assertEquals(false, vm.state.value.complete)
    }

    @Test
    fun `a row's posters are its first four titles`() = runTest {
        val gateway = gateway(children = listOf("m1", "m2", "m3", "m4", "m5"))
        val vm = viewModel(gateway)
        vm.open()
        assertEquals(0, gateway.childrenCalls.size)

        val posters = vm.posters("a1")

        assertEquals(listOf(FakeCoreGateway.ChildrenCall("a1", SortOrder.INDEX_NUMBER, 0u, 4u)), gateway.childrenCalls)
        assertEquals(listOf("m1", "m2", "m3", "m4"), posters.map { it.id })
    }

    @Test
    fun `the jump letter is cleared once the page has hidden it`() = runTest {
        val vm = viewModel(gateway())
        vm.open()
        vm.press(Key.DirectionDown, 3)
        assertEquals("B", vm.state.value.jump)

        vm.letterShown()

        assertNull(vm.state.value.jump)
    }

    @Test
    fun `writing a choice drops a repeated id`() {
        val rows = listOf(ChosenCollection("a1", "Alpha"), ChosenCollection("a1", "Alpha"))
        val settings = defaultTestSettings().copy(homeCollections = listOf(theirs, HomeCollection(ME, "b1", "Beta")))

        assertEquals(listOf(theirs, HomeCollection(ME, "a1", "Alpha")), settings.withHomeCollections(ME, rows).homeCollections)
    }
}
