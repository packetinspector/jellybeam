package tv.jellybeam.data

import java.lang.reflect.Proxy
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.jellybeam_core.AccountEpochs
import uniffi.jellybeam_core.AccountInfo
import uniffi.jellybeam_core.JellybeamCoreInterface
import uniffi.jellybeam_core.LockAttempt
import uniffi.jellybeam_core.LockStep

/** docs/33 §1: the lock calls reach the core with the account's identity and the steps, and its answer comes back. */
class RealCoreGatewayLockTest {

    private val account = AccountInfo(serverUrl = "http://a.test", userId = "u-a", userName = "a", locked = true)
    private val steps = listOf(LockStep.UP, LockStep.UP, LockStep.DOWN, LockStep.LEFT)
    private val calls = mutableListOf<Pair<String, List<Any?>>>()

    private val gateway = RealCoreGateway(
        core = CompletableDeferred(
            Proxy.newProxyInstance(
                JellybeamCoreInterface::class.java.classLoader,
                arrayOf(JellybeamCoreInterface::class.java),
            ) { _, method, args ->
                when (val name = method.name.substringBefore('-')) {
                    "accountEpochs" -> AccountEpochs(epoch = 0uL, parked = null)
                    else -> {
                        calls += name to args.orEmpty().toList()
                        if (name == "tryAccountLock") LockAttempt.Rejected(waitMs = 30_000uL) else Unit
                    }
                }
            } as JellybeamCoreInterface,
        ),
        backgroundScope = CoroutineScope(Job()),
    )

    @Test
    fun `set, try and remove name the account by server and user`() = runBlocking<Unit> {
        gateway.setAccountLock(account.identity, steps)
        val attempt = gateway.tryAccountLock(account.identity, steps)
        gateway.removeAccountLock(account.identity)

        assertEquals(LockAttempt.Rejected(waitMs = 30_000uL), attempt)
        assertEquals(
            listOf(
                "setAccountLock" to listOf(account.identity, steps),
                "tryAccountLock" to listOf(account.identity, steps),
                "removeAccountLock" to listOf(account.identity),
            ),
            calls,
        )
    }
}
