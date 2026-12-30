package dev.tillroll

import dev.tillroll.PrinterRules.Endpoint
import dev.tillroll.PrinterRules.Interface
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The same cases as the Rust crate's `printer_rules.rs`. */
class PrinterRulesTest {
    private fun words(s: String) = s.split(' ').filter { it.isNotEmpty() }

    private fun interfaces(s: String) = words(s).map { one ->
        val f = one.split(':')
        Interface(
            f[0].toInt(), f[1].toInt(), f[2].toInt(16), f[3].toInt(16),
            f[4].split(',').map { Endpoint(it.take(2).toInt(16), it.endsWith('b')) },
        )
    }

    @Test
    fun theSharedCasesHold() {
        var run = 0
        File(System.getProperty("printer_rules")!!).forEachLine { line ->
            if (line.isEmpty() || line.startsWith("#")) return@forEachLine
            val f = line.split('|')
            when (f[0]) {
                "id" -> {
                    val id = PrinterRules.decode(f[1])
                    assertEquals(line, f[2] == "ok", id != null)
                    if (id != null) assertEquals(line, f[1], id.encode())
                }
                "find" -> {
                    val saved = PrinterRules.decode(f[1])!!
                    val now = words(f[2]).map { PrinterRules.decode(it)!! }
                    assertEquals(line, f[3], PrinterRules.find(saved, now)?.toString() ?: "-")
                    val strict = try {
                        PrinterRules.findStrict(saved, now).toString()
                    } catch (e: Failure) {
                        e.reason
                    }
                    assertEquals("strict: $line", f[4], strict)
                }
                "kind" -> {
                    val r = PrinterRules.classify(f[1].toInt(16), interfaces(f[2]))
                    assertEquals(line, f[3], r?.let { "${it.kind} ${it.number} ${it.alt} %02x".format(it.endpoint) } ?: "-")
                }
                else -> error("unknown case $line")
            }
            run++
        }
        assertTrue("only $run cases read", run > 25)
    }
}
