package dev.tillroll

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothClass
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import io.flutter.embedding.engine.plugins.activity.ActivityPluginBinding
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.common.PluginRegistry
import java.io.IOException
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Bluetooth Classic printers paired in the system settings.
 *
 * Many cheap portable printers refuse a secure connection, so three ways are
 * tried: secure, insecure, and channel 1 directly.
 */
@SuppressLint("MissingPermission") // Checked in [allowed] before any of it.
internal class BluetoothPrinters(private val context: Context) :
    PluginRegistry.RequestPermissionsResultListener {
    private companion object {
        /** The serial port service every such printer has. */
        val SERIAL_PORT: UUID = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")
        const val PERMISSION_REQUEST = 0x7169
        const val CHUNK = 4096

        /** How long one chunk may wait on the printer (no paper, cover open). */
        const val STALL_TIMEOUT_MS = 20_000L

        /** Words in printers' names, for the many that report no device type. */
        val NAME_HINTS = listOf(
            "print", "pos", "receipt", "thermal", "xp-", "p300", "p323", "rpp", "mpt", "mtp",
            "ppt", "spp-r", "bixolon", "goojprt", "zjiang", "sunmi", "btp", "znt", "esc/pos",
        )
    }

    private val adapter =
        (context.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter
    private val worker = Worker()
    private var asking: MethodChannel.Result? = null

    /** The open link (worker thread only). */
    private var socket: BluetoothSocket? = null
    private var linked: String? = null

    var activity: ActivityPluginBinding? = null
        set(value) {
            field?.removeRequestPermissionsResultListener(this)
            field = value
            value?.addRequestPermissionsResultListener(this)
        }

    fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "isOn" -> result.success(adapter?.isEnabled == true)
            "requestPermission" -> ask(result)
            "list" -> worker.answer(result) {
                allowed()
                adapter?.bondedDevices.orEmpty().filter(::looksLikePrinter)
                    .map { mapOf("address" to it.address, "name" to (it.name ?: it.address)) }
            }
            "isConnected" -> worker.answer(result) { socket?.isConnected == true }
            "connect" -> {
                val address = call.argument<String>("address")!!
                worker.answer(result) { connect(address) }
            }
            "write" -> {
                val bytes = call.argument<ByteArray>("bytes")!!
                worker.answer(result) { write(bytes) }
            }
            "disconnect" -> worker.answer(result) { disconnect() }
            else -> result.notImplemented()
        }
    }

    fun close() {
        activity = null
        asking?.success(false)
        asking = null
        worker.close(::disconnect)
    }

    // Permission (needed since Android 12)

    private fun isAllowed() = Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
        context.checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) ==
        PackageManager.PERMISSION_GRANTED

    private fun allowed() {
        if (!isAllowed()) throw Failure("permission", "Android has not allowed Bluetooth")
    }

    private fun ask(result: MethodChannel.Result) {
        if (isAllowed()) return result.success(true)
        val screen = activity?.activity
            ?: return result.error("permission", "No screen is open to ask on", null)
        if (asking != null) {
            return result.error("busy", "Another Bluetooth permission question is open", null)
        }
        asking = result
        screen.requestPermissions(arrayOf(Manifest.permission.BLUETOOTH_CONNECT), PERMISSION_REQUEST)
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ): Boolean {
        if (requestCode != PERMISSION_REQUEST) return false
        asking?.success(isAllowed())
        asking = null
        return true
    }

    // Finding

    /** Leaves out only what is clearly something else: better one stray
     *  device in the list than a hidden printer. */
    private fun looksLikePrinter(device: BluetoothDevice): Boolean {
        val name = device.name.orEmpty().lowercase()
        if (NAME_HINTS.any { it in name }) return true
        return when (device.bluetoothClass?.majorDeviceClass) {
            null,
            BluetoothClass.Device.Major.IMAGING,
            BluetoothClass.Device.Major.MISC,
            BluetoothClass.Device.Major.UNCATEGORIZED -> true
            else -> false
        }
    }

    // The link

    private fun connect(address: String): Boolean {
        allowed()
        if (linked == address && socket?.isConnected == true) return true
        disconnect()
        val device = try {
            adapter?.getRemoteDevice(address)
        } catch (_: IllegalArgumentException) {
            null
        } ?: return false
        val opened = open { device.createRfcommSocketToServiceRecord(SERIAL_PORT) }
            ?: open { device.createInsecureRfcommSocketToServiceRecord(SERIAL_PORT) }
            ?: open {
                device.javaClass.getMethod("createRfcommSocket", Int::class.javaPrimitiveType)
                    .invoke(device, 1) as BluetoothSocket
            }
            ?: return false
        socket = opened
        linked = address
        return true
    }

    private fun open(make: () -> BluetoothSocket): BluetoothSocket? {
        var made: BluetoothSocket? = null
        return try {
            make().also { made = it }.apply { connect() }
        } catch (_: Exception) {
            runCatching { made?.close() }
            null
        }
    }

    private fun write(bytes: ByteArray): Boolean {
        val link = socket ?: return false
        // A Bluetooth write has no timeout of its own: closing the link from
        // another thread is what ends one that is stuck.
        val stalled = AtomicBoolean()
        val giveUp = Runnable {
            stalled.set(true)
            runCatching { link.close() }
        }
        try {
            for (start in bytes.indices step CHUNK) {
                worker.main.postDelayed(giveUp, STALL_TIMEOUT_MS)
                link.outputStream.write(bytes, start, minOf(CHUNK, bytes.size - start))
                worker.main.removeCallbacks(giveUp)
            }
        } catch (e: IOException) {
            if (stalled.get()) throw Failure("timeout", "The Bluetooth printer stopped taking data")
            throw e
        } finally {
            worker.main.removeCallbacks(giveUp)
        }
        return true
    }

    private fun disconnect() {
        runCatching { socket?.close() }
        socket = null
        linked = null
    }
}
