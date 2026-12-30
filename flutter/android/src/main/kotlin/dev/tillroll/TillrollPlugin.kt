package dev.tillroll

import android.os.Handler
import android.os.Looper
import io.flutter.embedding.engine.plugins.FlutterPlugin
import io.flutter.embedding.engine.plugins.activity.ActivityAware
import io.flutter.embedding.engine.plugins.activity.ActivityPluginBinding
import io.flutter.plugin.common.MethodChannel
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

class TillrollPlugin : FlutterPlugin, ActivityAware {
    private var usb: UsbPrinters? = null
    private var bluetooth: BluetoothPrinters? = null
    private var channels = emptyList<MethodChannel>()

    override fun onAttachedToEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        val usb = UsbPrinters(binding.applicationContext)
        val bluetooth = BluetoothPrinters(binding.applicationContext)
        this.usb = usb
        this.bluetooth = bluetooth
        channels = listOf(
            MethodChannel(binding.binaryMessenger, "dev.tillroll/usb").apply {
                setMethodCallHandler(usb::handle)
            },
            MethodChannel(binding.binaryMessenger, "dev.tillroll/bluetooth").apply {
                setMethodCallHandler(bluetooth::handle)
            },
        )
    }

    override fun onDetachedFromEngine(binding: FlutterPlugin.FlutterPluginBinding) {
        channels.forEach { it.setMethodCallHandler(null) }
        channels = emptyList()
        usb?.close()
        bluetooth?.close()
        usb = null
        bluetooth = null
    }

    override fun onAttachedToActivity(binding: ActivityPluginBinding) {
        bluetooth?.activity = binding
    }

    override fun onReattachedToActivityForConfigChanges(binding: ActivityPluginBinding) {
        bluetooth?.activity = binding
    }

    override fun onDetachedFromActivity() {
        bluetooth?.activity = null
    }

    override fun onDetachedFromActivityForConfigChanges() {
        bluetooth?.activity = null
    }
}

/** Runs slow work off the main thread and answers on it. */
internal class Worker {
    val main = Handler(Looper.getMainLooper())
    private val io: ExecutorService = Executors.newSingleThreadExecutor()

    fun answer(result: MethodChannel.Result, work: () -> Any?) = io.execute {
        val reply: () -> Unit = try {
            val value = work();
            { result.success(value) }
        } catch (e: Failure) {
            { result.error(e.reason, e.message, null) }
        } catch (e: SecurityException) {
            { result.error("permission", e.message, null) }
        } catch (e: Throwable) {
            { result.error("io", e.message ?: e.javaClass.simpleName, null) }
        }
        main.post(reply)
    }

    /** Let what is running finish, then run [last] and stop. */
    fun close(last: () -> Unit = {}) {
        io.execute(last)
        io.shutdown()
    }
}
