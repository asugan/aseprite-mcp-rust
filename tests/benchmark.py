"""Measure the server over stdio against the local Aseprite CLI.

Usage: cargo build --release --locked && python3 tests/benchmark.py
Set ASEPRITE_SERVER to measure another build. Prints the median of 5 runs.
"""
import json
import os
from pathlib import Path
from statistics import median
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get('ASEPRITE_SERVER', ROOT / 'target/release/aseprite-mcp-rust')).resolve()
RUNS = 5


class Server:
    def __init__(self, sprite):
        self.sprite = sprite
        start = perf_counter()
        self.p = subprocess.Popen([BINARY], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL, text=True)
        self.rpc('initialize', {'protocolVersion': '2025-06-18', 'capabilities': {},
                                'clientInfo': {'name': 'benchmark', 'version': '1'}})
        self.rpc('notifications/initialized', {}, notify=True)
        assert len(self.rpc('tools/list', {})['tools']) == 144
        self.startup = perf_counter() - start

    def rpc(self, method, params, notify=False):
        req = dict(jsonrpc='2.0', method=method, params=params)
        if not notify:
            req['id'] = 1
        self.p.stdin.write(json.dumps(req) + '\n')
        self.p.stdin.flush()
        if not notify:
            reply = json.loads(self.p.stdout.readline())
            assert 'error' not in reply, reply
            return reply['result']

    def call(self, name, **args):
        result = self.rpc('tools/call', dict(name=name, arguments=dict(filename=self.sprite, **args)))
        assert not result.get('isError'), result
        return result['content'][0]['text']

    def memory_mib(self):
        try:
            status = Path(f'/proc/{self.p.pid}/status').read_text()
        except OSError:
            return None
        kib = next(int(l.split()[1]) for l in status.splitlines() if l.startswith('VmRSS:'))
        return kib / 1024

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def timed(fn):
    start = perf_counter()
    fn()
    return perf_counter() - start


if __name__ == '__main__':
    times = {k: [] for k in ['Startup and tool listing', '20 separate edits',
                             '20 edits in one batch', 'Repeated preview (cached)']}
    memory = []
    with TemporaryDirectory() as tmp:
        for run in range(RUNS):
            server = Server(str(Path(tmp) / f'run{run}.aseprite'))
            times['Startup and tool listing'].append(server.startup)
            memory.append(server.memory_mib())
            server.call('create_canvas', width=32, height=32)
            server.call('add_layer', layer_name='body')
            edits = [dict(layer_name='body', frame_index=1, x=i, y=i, rows=['R'],
                          legend={'R': '#FF0000'}) for i in range(20)]
            times['20 separate edits'].append(
                timed(lambda: [server.call('draw_rows', **e) for e in edits]))
            ops = [dict(type='draw_rows', **e) for e in edits]
            times['20 edits in one batch'].append(
                timed(lambda: server.call('batch_operations', operations=ops)))
            server.call('view_sprite')
            times['Repeated preview (cached)'].append(timed(lambda: server.call('view_sprite')))
            rows = json.loads(server.call('read_rows', x=0, y=0, width=32, height=32))
            assert sum(row.count('A') for row in rows['rows']) == 20
            server.close()
    print(f'Median of {RUNS} runs')
    for name, values in times.items():
        print(f'{name}: {median(values) * 1000:.2f} ms')
    if None not in memory:
        print(f'Memory after start: {median(memory):.1f} MiB')
