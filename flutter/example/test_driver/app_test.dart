// Prints the Arabic receipt and a photo to a network printer, lists the USB
// printers, and checks the app says so:
// PRINTER=127.0.0.1:19100 flutter drive -t test_driver/app.dart
// STAR=1 as well sends the job in Star's language.
import 'dart:io';

import 'package:flutter_driver/flutter_driver.dart';

Future<void> main() async {
  final driver = await FlutterDriver.connect();
  try {
    await driver.waitFor(
      find.text('Drawn'),
      timeout: const Duration(seconds: 30),
    );
    if (Platform.environment['STAR'] == '1') {
      final star = find.byValueKey('star');
      await driver.scrollIntoView(star);
      await driver.tap(star);
    }
    final host = find.byValueKey('host');
    await driver.scrollIntoView(host);
    await driver.tap(host);
    await driver.enterText(Platform.environment['PRINTER']!);
    await driver.tap(find.byValueKey('print network'));
    await driver.waitFor(
      find.text('Sent to the printer'),
      timeout: const Duration(seconds: 20),
    );
    stdout.writeln('sent');
    final list = find.byType('ListView');
    final pick = find.byValueKey('pick photo');
    await driver.scrollUntilVisible(list, pick, dyScroll: 300);
    await driver.tap(pick);
    await driver.waitFor(
      find.text('Photo drawn'),
      timeout: const Duration(seconds: 20),
    );
    final shot = Platform.environment['SHOT'];
    if (shot != null) {
      await File(shot).writeAsBytes(await driver.screenshot());
    }
    final print = find.byValueKey('print network');
    await driver.scrollUntilVisible(list, print, dyScroll: -300);
    await driver.tap(print);
    await driver.waitFor(
      find.text('Sent to the printer'),
      timeout: const Duration(seconds: 20),
    );
    stdout.writeln('photo sent');
    final usb = find.byValueKey('find usb');
    await driver.scrollIntoView(usb);
    await driver.tap(usb);
    await driver.waitFor(
      find.text('USB printers listed'),
      timeout: const Duration(seconds: 20),
    );
    stdout.writeln('usb listed');
  } on Object {
    stdout.writeln(
      await driver.getText(
        find.byValueKey('status'),
        timeout: const Duration(seconds: 10),
      ),
    );
    rethrow;
  } finally {
    await driver.close();
  }
}
