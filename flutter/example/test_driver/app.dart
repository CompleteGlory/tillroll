// The example, driven by a tool: flutter run -t test_driver/app.dart
import 'dart:ui';

import 'package:example/main.dart' as app;
import 'package:flutter_driver/driver_extension.dart';
import 'package:image_picker_platform_interface/image_picker_platform_interface.dart';

void main() {
  enableFlutterDriverExtension();
  ImagePickerPlatform.instance = _OnePhoto();
  app.main();
}

/// Gives a drawn picture, as a tool cannot use the system's photo window.
class _OnePhoto extends ImagePickerPlatform {
  @override
  Future<XFile?> getImageFromSource({
    required ImageSource source,
    ImagePickerOptions options = const ImagePickerOptions(),
  }) async {
    final recorder = PictureRecorder();
    Canvas(recorder)
      ..drawCircle(const Offset(300, 300), 260, Paint())
      ..drawCircle(
        const Offset(220, 220),
        90,
        Paint()..color = const Color(0xFFB0B0B0),
      );
    final image = await recorder.endRecording().toImage(600, 600);
    final png = await image.toByteData(format: ImageByteFormat.png);
    return XFile.fromData(png!.buffer.asUint8List(), name: 'photo.png');
  }
}
