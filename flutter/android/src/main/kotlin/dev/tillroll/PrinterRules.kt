package dev.tillroll

/**
 * Which USB devices are printers, and how a saved one is found again. No
 * Android types, so it is tested without a device.
 *
 * The Rust crate's `model.rs` holds the same rules; change them together. Both
 * are checked against `printer_rules.txt`.
 */
object PrinterRules {
    private const val ID_TAG = "usb1"
    private const val PLATFORM = "android"

    const val CLASS_PRINTER = 0x07
    const val CLASS_VENDOR = 0xFF

    /** Interface classes of devices that are not printers: audio, CDC, HID,
     *  image, mass storage, hub, CDC data, smart card, video, wireless. */
    private val NOT_PRINTER_CLASSES =
        setOf(0x01, 0x02, 0x03, 0x06, 0x08, 0x09, 0x0A, 0x0B, 0x0E, 0xE0)

    /** Phones and tablets: Apple, Google. */
    private val NOT_PRINTER_VENDORS = setOf(0x05ac, 0x18d1)

    /** Makers of USB serial chips: WCH, Silicon Labs, FTDI, Prolific. */
    private val SERIAL_VENDORS = setOf(0x1a86, 0x10c4, 0x0403, 0x067b)

    fun isSerialBridge(vendor: Int) = vendor in SERIAL_VENDORS

    data class Endpoint(val address: Int, val bulk: Boolean) {
        val isBulkOut get() = bulk && address and 0x80 == 0
    }

    data class Interface(
        val number: Int,
        val alt: Int,
        val cls: Int,
        val subclass: Int,
        val endpoints: List<Endpoint>,
    )

    /** Where to write. */
    data class Route(val kind: String, val number: Int, val alt: Int, val endpoint: Int)

    /** The printer interface of a device, or null when it has none. Serial
     *  chips have none: they are written as a serial port. */
    fun classify(vendor: Int, interfaces: List<Interface>): Route? {
        if (isSerialBridge(vendor)) return null
        fun pick(cls: Int, kind: String) = interfaces
            .filter { i -> i.cls == cls && i.endpoints.any { it.isBulkOut } }
            .minWithOrNull(compareBy({ it.number }, { it.alt }))
            ?.let { i -> Route(kind, i.number, i.alt, i.endpoints.first { it.isBulkOut }.address) }
        pick(CLASS_PRINTER, "printer")?.let { return it }
        if (vendor in NOT_PRINTER_VENDORS) return null
        val other = interfaces.any {
            it.cls in NOT_PRINTER_CLASSES || (it.cls == CLASS_VENDOR && it.subclass == 0x42)
        }
        return if (other) null else pick(CLASS_VENDOR, "vendor")
    }

    /** A saved printer. [path] is where it was last seen, only a hint. */
    data class Id(
        val platform: String,
        val kind: String,
        val vendor: Int?,
        val product: Int?,
        val serial: String,
        val path: String,
    ) {
        constructor(kind: String, vendor: Int, product: Int, serial: String, path: String) :
            this(PLATFORM, kind, vendor, product, serial, path)

        fun encode() = listOf(
            ID_TAG, escape(platform), kind, hex(vendor), hex(product), escape(serial), escape(path),
        ).joinToString(";")

        /** Printer and vendor can be one device seen two ways; serial cannot. */
        val family get() = when (kind) { "serial" -> 1; "queue" -> 2; else -> 0 }
    }

    fun decode(text: String): Id? {
        val p = text.split(';')
        if (p.size != 7 || p[0] != ID_TAG) return null
        if (p[2] !in setOf("printer", "vendor", "serial", "queue")) return null
        fun id(s: String) = if (s.isEmpty()) null else s.toIntOrNull(16)?.takeIf { it in 0..0xffff }
        val vendor = id(p[3])
        val product = id(p[4])
        if (vendor == null && p[3].isNotEmpty() || product == null && p[4].isNotEmpty()) return null
        return Id(unescape(p[1]), p[2], vendor, product, unescape(p[5]), unescape(p[6]))
    }

    private fun hex(v: Int?) = if (v == null) "" else "%04x".format(java.util.Locale.ROOT, v and 0xffff)
    private fun escape(s: String) = s.replace("%", "%25").replace(";", "%3B")
    private fun unescape(s: String) = s.replace("%3B", ";").replace("%25", "%")

    /** The index of [saved] among the printers connected now, or null. A
     *  printer that moved is known by its serial number, then its path, and
     *  otherwise taken to be the first of its model. */
    fun find(saved: Id, now: List<Id>): Int? {
        fun first(test: (Id) -> Boolean) = now.indexOfFirst(test).takeIf { it >= 0 }
        if (saved.kind == "queue") return first { it.kind == "queue" && it.path == saved.path }
        first { it == saved }?.let { return it }
        if (saved.vendor == null || saved.product == null) {
            return first { it.family == saved.family && it.path == saved.path }
        }
        if (saved.serial.isNotEmpty()) {
            first { sameModel(it, saved) && it.serial == saved.serial }?.let { return it }
        }
        return first { sameModel(it, saved) && it.path == saved.path }
            ?: first { sameModel(it, saved) }
    }

    private fun sameModel(a: Id, b: Id) =
        a.family == b.family && a.vendor == b.vendor && a.product == b.product

    /** [find], but never a guess: a failure says `unplugged` or `ambiguous`. */
    fun findStrict(saved: Id, now: List<Id>): Int {
        val index = find(saved, now) ?: throw Failure("unplugged", "The USB printer is not connected")
        val found = now[index]
        if (saved.kind == "queue" || found == saved) return index
        if (saved.serial.isNotEmpty()) {
            if (found.serial == saved.serial) return index
            if (found.serial.isNotEmpty()) {
                throw Failure("unplugged", "Another printer of the same model is connected")
            }
        } else if (saved.vendor != null && saved.product != null && now.count { sameModel(it, found) } == 1) {
            return index
        }
        throw Failure("ambiguous", "Cannot tell which USB printer this is")
    }
}

/** A failure with one of the reason words the Dart side knows. */
class Failure(val reason: String, message: String) : Exception(message)
