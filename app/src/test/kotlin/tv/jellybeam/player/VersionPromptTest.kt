package tv.jellybeam.player

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import tv.jellybeam.data.CoreGateway
import tv.jellybeam.data.FakeCoreGateway
import tv.jellybeam.ui.detail.testItemDetail
import uniffi.jellybeam_core.Playability
import uniffi.jellybeam_core.VersionRow

/** docs/07 Several versions: the picker is only UI; nothing but a pick or an unasked press reaches the owner. */
@OptIn(ExperimentalCoroutinesApi::class)
class VersionPromptTest {
    private class Rig(test: TestScope, seen: Boolean = true) {
        val rows = listOf(row("main", 900_000_000L), row("short", 0L), row("plain", null))
        val gateway = FakeCoreGateway(itemDetailResultsByItemId = mapOf("movie" to Result.success(testItemDetail("movie", rows)))).apply {
            severalVersionsSeenResult = seen
            versionChoiceNeeded += "movie"
        }
        val tracker = PlaybackActivityTracker()
        val scope = test.backgroundScope
        val prompt = VersionPrompt(gateway, tracker, scope)

        fun waiting() = (tracker.state.value.request as? PlayerFlow.Request.Waiting)?.req
    }

    private fun rig(seen: Boolean = true, body: suspend Rig.() -> Unit) = runTest(UnconfinedTestDispatcher()) { Rig(this, seen).body() }

    @Test
    fun `with no such title ever seen a press goes straight on and asks nothing`() = rig(seen = false) {
        prompt.play("movie", fromStart = true)

        assertEquals(Req.Kind.Play("movie", Req.Start.Beginning), waiting()?.kind)
        assertEquals(Req.Origin.InApp, waiting()?.origin)
        assertTrue(gateway.versionChoiceCalls.isEmpty() && gateway.getItemDetailCalls.isEmpty())
    }

    @Test
    fun `a title that needs no choice plays without a request for its versions`() = rig {
        prompt.play("episode", fromStart = false)

        assertEquals(Req.Kind.Play("episode", Req.Start.Resume), waiting()?.kind)
        assertTrue(gateway.getItemDetailCalls.isEmpty())
        assertNull(prompt.prompt.value)
    }

    /** The hard rule: opening, looking and Back reach nothing, whichever way in and whatever plays. */
    @Test
    fun `asking and backing out leaves the owner and a player in PiP untouched`() = rig {
        val g = tracker.created(PlayerHandle(finishAndRemoveTask = { error("closed") }, liveItemId = { "other" }))
        tracker.send(PlayerEvent.PipEntered(g))
        val before = tracker.state.value
        listOf<() -> Unit>({ prompt.play("movie", false) }, { prompt.play("movie", true) }, { prompt.choose("movie") }).forEach { open ->
            open()
            assertEquals(rows, prompt.prompt.value?.rows)
            prompt.cancel()
            assertNull(prompt.prompt.value)
            assertEquals(before, tracker.state.value)
        }
    }

    @Test
    fun `a pick plays that version where its row said it starts`() = rig {
        listOf(false to listOf(Req.Start.Resume, Req.Start.Beginning, Req.Start.Resume), true to List(3) { Req.Start.Beginning }).forEach { (fromStart, starts) ->
            rows.zip(starts).forEach { (row, start) ->
                prompt.play("movie", fromStart)
                prompt.pick(row)
                assertNull(prompt.prompt.value)
                assertEquals(Req.Kind.Play("movie", start, TrackRequest(row.id, null, null)), waiting()?.kind)
            }
        }
    }

    @Test
    fun `the newest press wins over one still being checked`() = rig {
        gateway.versionChoiceGate = CompletableDeferred()
        prompt.play("movie", fromStart = false)
        prompt.play("episode", fromStart = false)
        gateway.versionChoiceGate?.complete(Unit)

        assertEquals(1L to Req.Kind.Play("episode"), waiting()?.let { it.id to it.kind })
        assertNull(prompt.prompt.value)
    }

    @Test
    fun `a cancel drops a check and a load in flight`() = rig {
        gateway.versionChoiceGate = CompletableDeferred()
        prompt.play("movie", fromStart = false)
        prompt.cancel()
        gateway.versionChoiceGate?.complete(Unit)

        assertNull(prompt.prompt.value)
        assertNull(waiting())
    }

    /** The sign-in form closes the picker on the same expired login that then fails its load. */
    @Test
    fun `a failure that lands after the cancel shows and plays nothing`() = rig {
        val gate = CompletableDeferred<Unit>()
        suspend fun late(): Nothing {
            withContext(NonCancellable) { gate.await() }
            error("expired")
        }
        val slowLoad = object : CoreGateway by gateway {
            override suspend fun getItemDetail(itemId: String, accountEpoch: ULong?) = late()
        }
        val slowCheck = object : CoreGateway by gateway {
            override suspend fun needsVersionChoice(itemId: String) = late()
        }
        val prompts = listOf(slowLoad, slowCheck).map { VersionPrompt(it, tracker, scope) }
        prompts.forEach { it.play("movie", fromStart = false) }
        prompts.forEach { it.cancel() }
        gate.complete(Unit)

        assertEquals(listOf(null, null), prompts.map { it.prompt.value })
        assertNull(waiting())
    }

    @Test
    fun `the title already playing expands at once but a restart of it asks`() = rig {
        tracker.created(PlayerHandle(finishAndRemoveTask = {}, liveItemId = { "movie" }))
        prompt.play("movie", fromStart = false)
        assertTrue(gateway.versionChoiceCalls.isEmpty())

        prompt.play("movie", fromStart = true)
        assertEquals(rows, prompt.prompt.value?.rows)
    }

    @Test
    fun `rows that cannot load say so and play nothing`() = rig {
        prompt.choose("unknown")

        assertEquals(true, prompt.prompt.value?.failed)
        assertNull(waiting())
    }

    /** A check that fails must not swallow the press: the core then plays the server's choice. */
    @Test
    fun `a failed check plays`() = rig {
        gateway.versionChoiceGate = CompletableDeferred<Unit>().apply { completeExceptionally(IllegalStateException("check")) }
        prompt.play("movie", fromStart = false)
        assertEquals(Req.Kind.Play("movie"), waiting()?.kind)
    }

    /** The stored count may be older than the server's: a Play press still plays, a look does not. */
    @Test
    fun `a title down to one version plays on a press and says so on a look`() = rig {
        val now = FakeCoreGateway(itemDetailResultsByItemId = mapOf("movie" to Result.success(testItemDetail("movie")))).apply {
            severalVersionsSeenResult = true
            versionChoiceNeeded += "movie"
        }
        val prompt = VersionPrompt(now, tracker, scope)
        prompt.choose("movie")
        assertEquals(true, prompt.prompt.value?.failed)
        assertNull(waiting())

        prompt.play("movie", fromStart = false)
        assertNull(prompt.prompt.value)
        assertEquals(Req.Kind.Play("movie"), waiting()?.kind)
    }

    /** docs/28 §4: a group's load that waits for a closing player is replaced by the pick, not by the look. */
    @Test
    fun `a waiting group load is left alone until a pick`() = rig {
        var leaves = 0
        tracker.send(HostEvent.RootChanged(PlayerFlow.Root.Home))
        tracker.send(HostEvent.MainShown)
        tracker.attachHost(RequestHost(start = {}, signInRequired = {}, leaveGroup = { leaves++ }, remoteDropped = {}, showMain = {}))
        val g = tracker.created(PlayerHandle(finishAndRemoveTask = {}, liveItemId = { "other" }))
        tracker.send(PlayerEvent.Leaving(g))
        tracker.arrive(Req.Kind.Play("group-item"), Req.Origin.Group)

        prompt.play("movie", fromStart = false)
        assertEquals(0, leaves)
        prompt.pick(rows.first())
        assertEquals(1, leaves)
    }
}

private fun row(id: String, resumeTicks: Long?) = 
    VersionRow(id, "Name $id", emptyList(), null, null, null, 1_000_000_000L, Playability.Unknown, false, resumeTicks)
