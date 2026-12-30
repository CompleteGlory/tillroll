/// Runs jobs for one printer one after another, so two receipts never mix.
/// Jobs for different printers do not wait for each other.
class JobQueue {
  final _last = <String, Future<void>>{};

  Future<T> run<T>(String printer, Future<T> Function() job) {
    final before = _last[printer];
    final result = before == null ? job() : before.then((_) => job());
    // The next job runs whether this one worked or not.
    final done = result.then<void>((_) {}, onError: (_) {});
    _last[printer] = done;
    done.whenComplete(() {
      if (identical(_last[printer], done)) _last.remove(printer);
    });
    return result;
  }
}
