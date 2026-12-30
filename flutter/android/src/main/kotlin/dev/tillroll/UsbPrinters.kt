package dev.tillroll

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.usb.UsbConstants
import android.hardware.usb.UsbDevice
import android.hardware.usb.UsbManager
import android.os.Build
import com.hoho.android.usbserial.driver.UsbSerialPort
import com.hoho.android.usbserial.driver.UsbSerialProber
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.io.IOException

/** USB printers over OTG: list them, ask for permission, write. */
internal class UsbPrinters(private val context: Context) {
    private companion object {
        /** The most Android takes in one transfer before version 9. */
        const val MAX_CHUNK = 16 * 1024
        const val WRITE_TIMEOUT_MS = 10_000
        const val DEFAULT_BAUD = 9600
        const val PERMISSION_TIMEOUT_MS = 60_000L
    }

    /** One printer connected now. [route] is null for a serial one. */
    private class Found(
        val id: PrinterRules.Id,
        val device: UsbDevice,
        val name: String,
        val route: PrinterRules.Route?,
    )

    private val manager = context.getSystemService(Context.USB_SERVICE) as? UsbManager
    private val worker = Worker()
    private val permissionAction = "${context.packageName}.TILLROLL_USB_PERMISSION"

    /** The one permission question open now (main thread only). */
    private var asking: MethodChannel.Result? = null
    private var receiver: BroadcastReceiver? = null
    private val giveUp = Runnable { finishAsking(false) }

    fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "list" -> worker.answer(result) {
                connected().map {
                    mapOf(
                        "id" to it.id.encode(),
                        "name" to it.name,
                        "serial" to (it.route == null),
                        "needsPermission" to !usb().hasPermission(it.device),
                    )
                }
            }
            "requestPermission" -> try {
                ask(find(call.argument("id")!!, strict = false).device, result)
            } catch (e: Failure) {
                result.error(e.reason, e.message, null)
            }
            "write" -> {
                val id = call.argument<String>("id")!!
                val bytes = call.argument<ByteArray>("bytes")!!
                val baud = call.argument<Int>("baud")?.takeIf { it > 0 } ?: DEFAULT_BAUD
                val strict = call.argument<Boolean>("strict") ?: false
                worker.answer(result) {
                    write(find(id, strict), bytes, baud)
                    null
                }
            }
            else -> result.notImplemented()
        }
    }

    fun close() {
        finishAsking(false)
        worker.close()
    }

    private fun usb() = manager ?: throw Failure("unsupported", "This device has no USB host")

    // Finding

    private fun connected(): List<Found> =
        manager?.deviceList?.values.orEmpty().sortedBy { it.deviceName }.mapNotNull(::printer)

    private fun printer(device: UsbDevice): Found? {
        // Android lists every alternate setting as an interface of its own.
        val route = PrinterRules.classify(
            device.vendorId,
            (0 until device.interfaceCount).map { device.getInterface(it) }.map { i ->
                PrinterRules.Interface(
                    i.id, i.alternateSetting, i.interfaceClass, i.interfaceSubclass,
                    (0 until i.endpointCount).map { i.getEndpoint(it) }.map {
                        PrinterRules.Endpoint(it.address, it.type == UsbConstants.USB_ENDPOINT_XFER_BULK)
                    },
                )
            },
        )
        // Not a printer interface: a serial driver may still know it.
        if (route == null && !PrinterRules.isSerialBridge(device.vendorId) && driver(device) == null) {
            return null
        }
        // Reading the serial number needs permission since Android 10.
        val serial = try {
            if (usb().hasPermission(device)) device.serialNumber.orEmpty() else ""
        } catch (_: SecurityException) {
            ""
        }
        val id = PrinterRules.Id(
            route?.kind ?: "serial", device.vendorId, device.productId, serial, device.deviceName,
        )
        return Found(id, device, nameOf(device), route)
    }

    private fun nameOf(device: UsbDevice): String {
        fun clean(s: String?) = s?.trim { it.isWhitespace() || it == '\u0000' }?.ifEmpty { null }
        val maker = clean(device.manufacturerName)
        val product = clean(device.productName)
        return when {
            product != null && (maker == null || product.contains(maker, ignoreCase = true)) -> product
            product != null -> "$maker $product"
            maker != null -> "$maker USB printer"
            else -> "USB printer %04x:%04x".format(device.vendorId, device.productId)
        }
    }

    private fun driver(device: UsbDevice) = try {
        UsbSerialProber.getDefaultProber().probeDevice(device)
    } catch (_: Exception) {
        null
    }

    private fun find(text: String, strict: Boolean): Found {
        val saved = PrinterRules.decode(text) ?: throw Failure("io", "Not a USB printer id")
        usb()
        val now = connected()
        val ids = now.map { it.id }
        val index = if (strict) PrinterRules.findStrict(saved, ids) else PrinterRules.find(saved, ids)
        return now[index ?: throw Failure("unplugged", "The USB printer is not connected")]
    }

    // Permission

    private fun ask(device: UsbDevice, result: MethodChannel.Result) {
        if (usb().hasPermission(device)) return result.success(true)
        if (asking != null) {
            return result.error("busy", "Another USB permission question is open", null)
        }
        asking = result
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                finishAsking(intent.getBooleanExtra(UsbManager.EXTRA_PERMISSION_GRANTED, false))
            }
        }
        this.receiver = receiver
        val filter = IntentFilter(permissionAction)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            context.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            @Suppress("UnspecifiedRegisterReceiverFlag")
            context.registerReceiver(receiver, filter)
        }
        worker.main.postDelayed(giveUp, PERMISSION_TIMEOUT_MS)
        // The system writes the answer into the intent, so it must be mutable,
        // and Android 14 allows that only for one that names its package.
        var flags = PendingIntent.FLAG_UPDATE_CURRENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) flags = flags or PendingIntent.FLAG_MUTABLE
        val intent = Intent(permissionAction).setPackage(context.packageName)
        try {
            usb().requestPermission(device, PendingIntent.getBroadcast(context, 0, intent, flags))
        } catch (_: Exception) {
            finishAsking(false)
        }
    }

    private fun finishAsking(allowed: Boolean) {
        worker.main.removeCallbacks(giveUp)
        receiver?.let(context::unregisterReceiver)
        receiver = null
        asking?.success(allowed)
        asking = null
    }

    // Writing

    private fun write(printer: Found, bytes: ByteArray, baud: Int) {
        if (!usb().hasPermission(printer.device)) {
            throw Failure("permission", "Android has not allowed this app to use the USB printer")
        }
        if (printer.route == null) {
            writeSerial(printer.device, bytes, baud)
        } else {
            writeBulk(printer.device, printer.route, bytes)
        }
    }

    private fun open(device: UsbDevice) = usb().openDevice(device)
        ?: throw Failure("unplugged", "The USB printer could not be opened")

    private fun writeBulk(device: UsbDevice, route: PrinterRules.Route, bytes: ByteArray) {
        val port = (0 until device.interfaceCount).map { device.getInterface(it) }
            .first { it.id == route.number && it.alternateSetting == route.alt }
        val endpoint = (0 until port.endpointCount).map { port.getEndpoint(it) }
            .first { it.address == route.endpoint }
        val connection = open(device)
        try {
            if (!connection.claimInterface(port, true)) {
                throw Failure("busy", "Another app or driver is using the USB printer")
            }
            if (port.alternateSetting != 0) connection.setInterface(port)
            var sent = 0
            while (sent < bytes.size) {
                val n = connection.bulkTransfer(
                    endpoint, bytes, sent, minOf(MAX_CHUNK, bytes.size - sent), WRITE_TIMEOUT_MS,
                )
                if (n < 0) throw Failure("timeout", "The USB printer stopped taking data")
                if (n == 0) throw Failure("io", "The USB printer took only part of the job")
                sent += n
            }
            connection.releaseInterface(port)
        } finally {
            connection.close()
        }
    }

    private fun writeSerial(device: UsbDevice, bytes: ByteArray, baud: Int) {
        val port = driver(device)?.ports?.firstOrNull()
            ?: throw Failure("unsupported", "No serial driver knows this USB device")
        val connection = open(device)
        try {
            port.open(connection)
            port.setParameters(baud, 8, UsbSerialPort.STOPBITS_1, UsbSerialPort.PARITY_NONE)
            // Some chips have no control lines.
            runCatching { port.dtr = true }
            runCatching { port.rts = true }
            for (start in bytes.indices step MAX_CHUNK) {
                val chunk = bytes.copyOfRange(start, minOf(start + MAX_CHUNK, bytes.size))
                // Ten bits to a byte on the wire, and twice that to be safe.
                val wire = (chunk.size * 20_000L / baud).toInt()
                port.write(chunk, maxOf(WRITE_TIMEOUT_MS, wire))
            }
        } catch (e: IOException) {
            val why = e.message.orEmpty()
            val timedOut = e.javaClass.simpleName.contains("Timeout") || why.contains("timeout", true)
            throw Failure(if (timedOut) "timeout" else "io", "The serial printer failed: $why")
        } finally {
            runCatching { port.close() }
            connection.close()
        }
    }
}
