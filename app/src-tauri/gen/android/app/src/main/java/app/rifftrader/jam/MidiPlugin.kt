package app.rifftrader.jam

// MIDI for the Android app (its window has no Web MIDI): lists the phone's MIDI devices (a USB pedal board, a
// synth), sends the reply's notes and the clock to the one chosen, and collects what comes in from all of them
// (the footswitch and expression pedal), which the page fetches every few milliseconds.

import android.app.Activity
import android.content.Context
import android.media.midi.MidiDevice
import android.media.midi.MidiDeviceInfo
import android.media.midi.MidiInputPort
import android.media.midi.MidiManager
import android.media.midi.MidiOutputPort
import android.media.midi.MidiReceiver
import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.util.concurrent.ConcurrentLinkedQueue

@InvokeArg
class OpenOutArgs {
  var name: String = ""
}

@InvokeArg
class SendArgs {
  var delays: DoubleArray = doubleArrayOf()
  var data: Array<IntArray> = arrayOf()
}

@TauriPlugin
class MidiPlugin(private val activity: Activity) : Plugin(activity) {
  private val manager: MidiManager? = activity.getSystemService(Context.MIDI_SERVICE) as MidiManager?
  private val thread = HandlerThread("riff-trader-midi").apply { start() }
  private val handler = Handler(thread.looper)
  private var outDevice: MidiDevice? = null
  private var outPort: MidiInputPort? = null
  private val inDevices = mutableListOf<MidiDevice>()
  private val inPorts = mutableListOf<MidiOutputPort>()
  private val incoming = ConcurrentLinkedQueue<JSObject>()

  private fun name(info: MidiDeviceInfo): String =
    info.properties.getString(MidiDeviceInfo.PROPERTY_NAME) ?: info.properties.getString(MidiDeviceInfo.PROPERTY_PRODUCT) ?: "MIDI device ${info.id}"

  @Suppress("DEPRECATION")
  private fun devices(): Array<MidiDeviceInfo> = manager?.devices ?: arrayOf()

  @Command
  fun ports(invoke: Invoke) {
    val ins = JSArray()
    val outs = JSArray()
    for (d in devices()) {
      if (d.outputPortCount > 0) ins.put(name(d))   // it sends to us
      if (d.inputPortCount > 0) outs.put(name(d))   // we send to it
    }
    val r = JSObject()
    r.put("inputs", ins)
    r.put("outputs", outs)
    invoke.resolve(r)
  }

  @Command
  fun openOut(invoke: Invoke) {
    val args = invoke.parseArgs(OpenOutArgs::class.java)
    try { outPort?.close(); outDevice?.close() } catch (e: Exception) {}
    outPort = null; outDevice = null
    val info = devices().firstOrNull { it.inputPortCount > 0 && name(it) == args.name }
    if (args.name.isEmpty()) { invoke.resolve(); return }
    if (info == null || manager == null) { invoke.reject("${args.name} isn't plugged in"); return }
    manager.openDevice(info, { dev ->
      if (dev != null) { outDevice = dev; outPort = dev.openInputPort(0) }
    }, handler)
    invoke.resolve()
  }

  @Command
  fun send(invoke: Invoke) {
    val args = invoke.parseArgs(SendArgs::class.java)
    for (i in args.data.indices) {
      val bytes = ByteArray(args.data[i].size) { k -> args.data[i][k].toByte() }
      val delay = if (i < args.delays.size) args.delays[i].toLong().coerceAtLeast(0) else 0L
      handler.postDelayed({ try { outPort?.send(bytes, 0, bytes.size) } catch (e: Exception) {} }, delay)
    }
    invoke.resolve()
  }

  @Command
  fun listen(invoke: Invoke) {
    try { inPorts.forEach { it.close() }; inDevices.forEach { it.close() } } catch (e: Exception) {}
    inPorts.clear(); inDevices.clear()
    val m = manager
    if (m == null) { invoke.reject("This phone has no MIDI"); return }
    for (info in devices()) {
      if (info.outputPortCount == 0) continue
      val port = name(info)
      m.openDevice(info, { dev ->
        if (dev != null) {
          inDevices.add(dev)
          for (p in 0 until info.outputPortCount) {
            val op = dev.openOutputPort(p) ?: continue
            inPorts.add(op)
            op.connect(object : MidiReceiver() {
              override fun onSend(msg: ByteArray, offset: Int, count: Int, timestamp: Long) {
                // a packet can hold several messages: split it at each status byte
                var i = offset
                val end = offset + count
                while (i < end) {
                  val st = msg[i].toInt() and 0xff
                  if (st < 0x80) { i++; continue }
                  val len = when {
                    st >= 0xf8 -> 1
                    st and 0xf0 == 0xc0 || st and 0xf0 == 0xd0 -> 2
                    st >= 0xf0 -> 1
                    else -> 3
                  }
                  val arr = JSArray()
                  for (k in 0 until len) if (i + k < end) arr.put(msg[i + k].toInt() and 0xff)
                  val o = JSObject(); o.put("data", arr); o.put("port", port)
                  if (st < 0xf8) incoming.add(o)
                  i += len
                }
              }
            })
          }
        }
      }, Handler(Looper.getMainLooper()))
    }
    invoke.resolve()
  }

  @Command
  fun poll(invoke: Invoke) {
    val arr = JSArray()
    while (true) { val o = incoming.poll() ?: break; arr.put(o) }
    val r = JSObject()
    r.put("messages", arr)
    invoke.resolve(r)
  }
}
