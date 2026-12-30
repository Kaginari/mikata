/** The board's real server, as the end-to-end suites that start one end it. */
import type { ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { rmSync } from 'node:fs';

/**
 * Ends the server (by force after ten seconds), waits until it is gone, then deletes its folder.
 * A server still ending may write its state once more, and `rmSync`'s retries do not list a
 * folder again: a file that lands during the delete fails it for good, and with it a test that
 * passed.
 */
export async function endServer(server: ChildProcess | undefined, root: string | undefined) {
  if (server && server.exitCode === null && server.signalCode === null) {
    const gone = once(server, 'exit');
    server.kill('SIGTERM');
    const late = setTimeout(() => server.kill('SIGKILL'), 10_000);
    await gone;
    clearTimeout(late);
  }
  if (root) rmSync(root, { recursive: true, force: true });
}
