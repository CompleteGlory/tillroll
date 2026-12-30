// The example, driven by a tool: flutter run -t test_driver/app.dart
import 'package:example/main.dart' as app;
import 'package:flutter_driver/driver_extension.dart';

void main() {
  enableFlutterDriverExtension();
  app.main();
}
