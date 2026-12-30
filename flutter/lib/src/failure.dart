/// Why a print or a drawing failed.
enum TillrollReason {
  /// The USB printer is not connected or is off.
  unplugged('unplugged'),

  /// The system does not allow this app to use the printer.
  permission('permission'),

  /// Another app or driver is using the printer.
  busy('busy'),

  /// The printer stopped taking data: often no paper, or its cover is open.
  timeout('timeout'),

  /// Strict mode only: two printers of one model cannot be told apart.
  ambiguous('ambiguous'),

  /// This platform cannot print this way.
  unsupported('unsupported'),

  /// No printer answered at this network or Bluetooth address.
  unreachable('unreachable'),

  /// Bluetooth is turned off.
  bluetoothOff('bluetooth_off'),

  /// A font file could not be read.
  badFont('bad_font'),

  /// An image or QR code in the receipt could not be drawn.
  badReceipt('bad_receipt'),

  /// Anything else the system said.
  io('io');

  const TillrollReason(this.code);

  /// A stable word for logs.
  final String code;

  static TillrollReason of(String code) => values.firstWhere(
    (reason) => reason.code == code,
    orElse: () => TillrollReason.io,
  );
}

/// A failed print or drawing. A failed job is never sent again by itself:
/// after [TillrollReason.timeout] or [TillrollReason.io], part of it may
/// already be on paper.
class TillrollException implements Exception {
  const TillrollException(this.reason, [this.detail = '']);

  final TillrollReason reason;

  /// Technical detail for logs. Never holds what was being printed.
  final String detail;

  @override
  String toString() =>
      'TillrollException(${reason.code}${detail.isEmpty ? '' : ': $detail'})';
}
