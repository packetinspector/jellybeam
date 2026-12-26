package tv.jellybeam.ui.report

import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import java.io.IOException
import java.net.InetAddress
import java.net.Socket
import java.util.concurrent.Executor
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import tv.jellybeam.MainDispatcherRule
import tv.jellybeam.diag.DiagLog
import tv.jellybeam.diag.ReportServer
import tv.jellybeam.diag.ReportSnapshot
import tv.jellybeam.diag.SummaryInputs

/** docs/21 §4 Lifetime: the page answers only in the foreground, and answers again after a trip Home. */
class ReportLifetimeTest {
    @get:Rule
    val mainDispatcherRule = MainDispatcherRule()

    @get:Rule
    val tempFolder = TemporaryFolder()

    private class Owner : LifecycleOwner {
        override val lifecycle = LifecycleRegistry.createUnsafe(this)
    }

    private object Silent : ReportServer.Listener {
        override fun onPageServed() = Unit
        override fun onLogServed() = Unit
    }

    private fun server(): ReportServer {
        val inputs = SummaryInputs("0.1.0", 1, "14", 34, "Acme", "Box", "10.9.0", 1, "DirectPlay")
        val diag = DiagLog(dir = tempFolder.newFolder(), clock = { 0L }, executor = Executor { it.run() }, mirror = {})
        return ReportServer(ReportSnapshot(inputs, diag, null), port = 0, listener = Silent)
    }

    private fun answers(port: Int): Boolean = try {
        Socket(InetAddress.getLoopbackAddress(), port).use { true }
    } catch (_: IOException) {
        false
    }

    /** The kernel lets a listener answer until its blocked accept wakes, just after close returns. */
    private suspend fun awaitClosed(port: Int) = withTimeout(5_000) { while (answers(port)) delay(10) }

    @Test
    fun `a trip Home closes the report and coming back serves a new one`() = runBlocking {
        val owner = Owner()
        owner.lifecycle.currentState = Lifecycle.State.STARTED
        val started = Channel<ReportServer.Info>(Channel.UNLIMITED)
        var resets = 0
        val job = launch(Dispatchers.Default) {
            owner.serveWhileStarted(reset = { resets++ }, started = { started.trySend(it) }, expired = {}) { server() }
        }
        val first = withTimeout(5_000) { started.receive() }
        assertTrue(answers(first.port))

        owner.lifecycle.currentState = Lifecycle.State.CREATED
        awaitClosed(first.port)

        owner.lifecycle.currentState = Lifecycle.State.STARTED
        val second = withTimeout(5_000) { started.receive() }
        assertTrue(answers(second.port))
        assertEquals(2, resets)

        job.cancel()
        job.join()
        awaitClosed(second.port)
    }
}
