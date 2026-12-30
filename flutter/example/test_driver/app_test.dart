// Prints the Arabic receipt to a network printer, and checks the app says so:
// PRINTER=127.0.0.1:19100 flutter drive -t test_driver/app.dart
import 'dart:io';

import 'package:flutter_driver/flutter_driver.dart';

Future<void> main() async {
  final driver = await FlutterDriver.connect();
  try {
    await driver.waitFor(find.text('Drawn'));
    await driver.tap(find.byValueKey('host'));
    await driver.enterText(Platform.environment['PRINTER']!);
    await driver.tap(find.byValueKey('print network'));
    await driver.waitFor(
      find.text('Sent to the printer'),
      timeout: const Duration(seconds: 20),
    );
    stdout.writeln('sent');
    final shot = Platform.environment['SHOT'];
    if (shot != null) {
      await File(shot).writeAsBytes(await driver.screenshot());
    }
  } on Object {
    stdout.writeln(await driver.getText(find.byValueKey('status')));
    rethrow;
  } finally {
    await driver.close();
  }
}
