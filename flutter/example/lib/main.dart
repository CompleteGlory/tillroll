import 'dart:async';
import 'dart:ui' as ui;

import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tillroll/tillroll.dart';

void main() => runApp(const ExampleApp());

class ExampleApp extends StatelessWidget {
  const ExampleApp({super.key});

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'tillroll',
    theme: ThemeData(colorSchemeSeed: Colors.teal),
    home: const PrintPage(),
  );
}

const _arabic = [
  ReceiptText('مقهى النيل', size: 44, bold: true, align: ReceiptAlign.center),
  ReceiptText('شارع النيل، القاهرة', size: 24, align: ReceiptAlign.center),
  ReceiptRule(),
  ReceiptBox('A 27'),
  ReceiptRow('قهوة تركي × 2', '110.00'),
  ReceiptText('سكر مظبوط', size: 24, indent: 24),
  ReceiptRow('Iced Latte كبير', '85.00'),
  ReceiptRule(),
  ReceiptRow('الإجمالي', '195.00 ج.م', size: 36, bold: true),
  ReceiptGap(12),
  ReceiptQr('https://example.com/r/27'),
  ReceiptText('شكراً لزيارتكم', align: ReceiptAlign.center),
];

const _english = [
  ReceiptText('Nile Café', size: 44, bold: true, align: ReceiptAlign.center),
  ReceiptText('Nile Street, Cairo', size: 24, align: ReceiptAlign.center),
  ReceiptRule(),
  ReceiptBox('A 27'),
  ReceiptRow('Turkish coffee × 2', '110.00'),
  ReceiptText('Medium sugar', size: 24, indent: 24),
  ReceiptRow('Iced latte, large', '85.00'),
  ReceiptRule(),
  ReceiptRow('Total', 'EGP 195.00', size: 36, bold: true),
  ReceiptGap(12),
  ReceiptQr('https://example.com/r/27'),
  ReceiptText('Thank you', align: ReceiptAlign.center),
];

/// What the page shows and does.
class PrintModel extends ChangeNotifier {
  final _picker = ImagePicker();

  /// False on a computer: the picker only opens a phone's camera.
  late final bool hasCamera = _picker.supportsImageSource(ImageSource.camera);

  bool arabic = true;

  /// A photo is drawn in place of the receipt.
  bool showsPhoto = false;
  PrinterLanguage language = PrinterLanguage.escPos;
  ReceiptImageData? receipt;
  ui.Image? preview;
  List<UsbPrinter> usb = const [];
  List<BluetoothPrinter> bluetooth = const [];
  String status = 'Ready';
  bool busy = false;

  Future<void> draw() => _show('Drawn', arabic ? _arabic : _english);

  Future<void> _show(
    String done,
    List<ReceiptBlock> blocks, {
    bool photo = false,
  }) => _run(done, () async {
    final drawn = await Tillroll.render(
      blocks,
      paper: Paper.mm80(rightToLeft: arabic),
    );
    final image = Completer<ui.Image>();
    ui.decodeImageFromPixels(
      drawn.toRgba(),
      drawn.width,
      drawn.height,
      ui.PixelFormat.rgba8888,
      image.complete,
    );
    preview = await image.future;
    receipt = drawn;
    showsPhoto = photo;
  });

  Future<void> choose({required bool arabic}) {
    this.arabic = arabic;
    return draw();
  }

  /// Draw a photo as ASCII art. tillroll gets the file as it is, and turns a
  /// sideways one upright.
  Future<void> usePhoto(ImageSource source) async {
    final XFile? file;
    try {
      file = await _picker.pickImage(
        source: source,
        requestFullMetadata: false,
      );
    } on PlatformException catch (e) {
      // The person said no to the camera, for example.
      status = 'Failed: ${e.code}';
      notifyListeners();
      return;
    }
    if (file == null) return;
    final picture = ReceiptTextPicture(await file.readAsBytes());
    await _show('Photo drawn', [picture], photo: true);
  }

  /// The commands the printer understands.
  void speak(PrinterLanguage language) {
    this.language = language;
    notifyListeners();
  }

  Future<void> findUsb() => _run('USB printers listed', () async {
    usb = await Tillroll.listUsb();
  });

  Future<void> findBluetooth() => _run('Bluetooth printers listed', () async {
    if (!await Tillroll.requestBluetoothPermission()) {
      throw const TillrollException(TillrollReason.permission);
    }
    bluetooth = await Tillroll.listBluetooth();
  });

  Future<void> printUsb(UsbPrinter printer) => _print((job) async {
    if (printer.needsPermission &&
        !await Tillroll.requestUsbPermission(printer.id)) {
      throw const TillrollException(TillrollReason.permission);
    }
    await Tillroll.sendUsb(printer.id, job);
  });

  Future<void> printBluetooth(BluetoothPrinter printer) =>
      _print((job) => Tillroll.sendBluetooth(printer.address, job));

  /// [address] is `host` or `host:port`.
  Future<void> printNetwork(String address) => _print((job) {
    final parts = address.trim().split(':');
    final port = parts.length > 1 ? int.tryParse(parts[1]) : null;
    return Tillroll.sendNetwork(parts.first, job, port: port ?? 9100);
  });

  Future<void> _print(Future<void> Function(Uint8List job) send) =>
      _run('Sent to the printer', () async {
        await send(await Tillroll.job(receipt!, language: language));
      });

  Future<void> _run(String done, Future<void> Function() work) async {
    busy = true;
    status = 'Working…';
    notifyListeners();
    try {
      await work();
      status = done;
    } on TillrollException catch (e) {
      status = 'Failed: ${e.reason.code}';
    } finally {
      busy = false;
      notifyListeners();
    }
  }
}

class PrintPage extends StatefulWidget {
  const PrintPage({super.key});

  @override
  State<PrintPage> createState() => _PrintPageState();
}

class _PrintPageState extends State<PrintPage> {
  final _model = PrintModel();
  final _host = TextEditingController();

  @override
  void initState() {
    super.initState();
    unawaited(_model.draw());
  }

  @override
  void dispose() {
    _host.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: _model,
    builder: (context, _) {
      final ready = !_model.busy && _model.receipt != null;
      return Scaffold(
        appBar: AppBar(title: const Text('tillroll')),
        // The status stays in sight while the page scrolls.
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
              child: Text(_model.status, key: const ValueKey('status')),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.all(16),
                children: [
                  SegmentedButton<bool>(
                    segments: const [
                      ButtonSegment(value: true, label: Text('العربية')),
                      ButtonSegment(value: false, label: Text('English')),
                    ],
                    // A photo is neither.
                    emptySelectionAllowed: _model.showsPhoto,
                    selected: {if (!_model.showsPhoto) _model.arabic},
                    onSelectionChanged: ready
                        ? (choice) => _model.choose(arabic: choice.first)
                        : null,
                  ),
                  const SizedBox(height: 12),
                  Wrap(
                    alignment: WrapAlignment.center,
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      OutlinedButton.icon(
                        key: const ValueKey('pick photo'),
                        onPressed: ready
                            ? () => _model.usePhoto(ImageSource.gallery)
                            : null,
                        icon: const Icon(Icons.photo_library),
                        label: const Text('Pick a photo'),
                      ),
                      if (_model.hasCamera)
                        OutlinedButton.icon(
                          onPressed: ready
                              ? () => _model.usePhoto(ImageSource.camera)
                              : null,
                          icon: const Icon(Icons.photo_camera),
                          label: const Text('Take a photo'),
                        ),
                    ],
                  ),
                  const SizedBox(height: 12),
                  Center(
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 288),
                      child: RawImage(image: _model.preview),
                    ),
                  ),
                  const Divider(height: 32),
                  SegmentedButton<PrinterLanguage>(
                    segments: const [
                      ButtonSegment(
                        value: PrinterLanguage.escPos,
                        label: Text('ESC/POS'),
                      ),
                      ButtonSegment(
                        value: PrinterLanguage.star,
                        label: Text('Star', key: ValueKey('star')),
                      ),
                    ],
                    selected: {_model.language},
                    onSelectionChanged: ready
                        ? (choice) => _model.speak(choice.first)
                        : null,
                  ),
                  const SizedBox(height: 8),
                  const Text(
                    'Most printers use ESC/POS. If nothing comes out, try the '
                    'other one.',
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    key: const ValueKey('host'),
                    controller: _host,
                    decoration: InputDecoration(
                      labelText: 'Network printer address',
                      suffixIcon: IconButton(
                        key: const ValueKey('print network'),
                        tooltip: 'Print',
                        icon: const Icon(Icons.print),
                        onPressed: ready
                            ? () => _model.printNetwork(_host.text)
                            : null,
                      ),
                    ),
                  ),
                  const SizedBox(height: 16),
                  OutlinedButton(
                    key: const ValueKey('find usb'),
                    onPressed: ready ? _model.findUsb : null,
                    child: const Text('Find USB printers'),
                  ),
                  for (final printer in _model.usb)
                    ListTile(
                      title: Text(printer.name),
                      trailing: const Icon(Icons.print),
                      onTap: ready ? () => _model.printUsb(printer) : null,
                    ),
                  OutlinedButton(
                    key: const ValueKey('find bluetooth'),
                    onPressed: ready ? _model.findBluetooth : null,
                    child: const Text('Find Bluetooth printers'),
                  ),
                  for (final printer in _model.bluetooth)
                    ListTile(
                      title: Text(printer.name),
                      trailing: const Icon(Icons.print),
                      onTap: ready
                          ? () => _model.printBluetooth(printer)
                          : null,
                    ),
                ],
              ),
            ),
          ],
        ),
      );
    },
  );
}
