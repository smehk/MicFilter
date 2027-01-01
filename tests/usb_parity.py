"""Rejoue le même dialogue USB/IP contre le serveur C# et le serveur Rust, puis compare.

python tests/usb_parity.py <RustParity.exe> <usb-serve.exe>
"""
import socket, struct, subprocess, sys


def read(sock, n):
    data = b""
    while len(data) < n:
        chunk = sock.recv(n - len(data))
        if not chunk:
            return data + b"<fin>"
        data += chunk
    return data


def run(command):
    process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    bus, port = process.stdout.readline().split()
    sock = socket.create_connection(("127.0.0.1", int(port)), timeout=5)
    log, sequence = [], [0]

    def reply(label):
        head = read(sock, 48)
        command, = struct.unpack_from(">I", head)
        length, _, count = struct.unpack_from(">iii", head, 24)
        direction_in = label.startswith("in ") or label.startswith("iso ")
        status, = struct.unpack_from(">i", head, 20)
        body = b""
        if command == 3 and direction_in and length > 0:
            body = read(sock, length + (16 * count if count > 0 else 0))
        log.append((label, head + body))

    def submit(direction, ep, length=0, count=0, setup=b"\0" * 8, extra=b"", frame=0):
        sequence[0] += 1
        head = struct.pack(">IIIIIIiiii8s", 1, sequence[0], 0x10001, direction, ep, 0, length, frame, count, 0, setup)
        sock.sendall(head + extra)
        return sequence[0]

    def control(kind, request, value, index, size):
        direction = kind >> 7
        setup = struct.pack("<BBHHH", kind, request, value, index, size)
        submit(direction, 0, size, 0, setup, b"\0" * size if not direction else b"")
        reply(f"{'in' if direction else 'out'} {kind},{request},{value:#x},{index},{size}")

    def iso(count, frame):
        info = b"".join(struct.pack(">IIII", 96 * i, 96, 0, 0) for i in range(count))
        return submit(1, 1, 96 * count, count, extra=info, frame=frame)

    sock.sendall(struct.pack(">II32s", 0x01118003, 0, bus.encode()))
    log.append(("import", read(sock, 320).replace(bus.encode(), b"B" * len(bus))))
    for value in (0x100, 0x200, 0x300, 0x301, 0x302, 0x303, 0x304, 0x600):
        control(128, 6, value, 0, 255)
    control(128, 6, 0x200, 0, 9)
    control(0, 5, 3, 0, 0)
    control(128, 8, 0, 0, 1)
    iso(4, 0)
    reply("iso inactif")
    control(0, 9, 1, 0, 0)
    control(128, 8, 0, 0, 1)
    control(1, 11, 1, 1, 0)
    control(129, 10, 0, 1, 1)
    control(128, 0, 0, 0, 2)
    control(162, 129, 0x100, 129, 3)
    control(33, 1, 0x100, 129, 3)
    process.stdin.write("feed\n")
    process.stdin.flush()
    assert process.stdout.readline().strip() == "ok"
    for frame in range(8):
        iso(10, frame * 10)
    for i in range(8):
        reply(f"iso {i}")
    first = iso(32, 100)
    second = iso(32, 132)
    sequence[0] += 1
    sock.sendall(struct.pack(">IIIIII24x", 2, sequence[0], 0x10001, 0, 0, second))
    reply("annulation")
    reply("iso 32")
    iso(32, 200)
    control_reply_first = struct.pack("<BBHHH", 1, 11, 0, 1, 0)
    submit(0, 0, 0, 0, control_reply_first)
    reply("purge")
    reply("out alt 0")
    sock.close()
    process.wait(timeout=5)
    return log, process.returncode


def main():
    reference, code_a = run([sys.argv[1], "usb"])
    port, code_b = run([sys.argv[2]])
    assert len(reference) == len(port), (len(reference), len(port))
    wrong = [label for (label, a), (_, b) in zip(reference, port) if a != b]
    for (label, a), (_, b) in zip(reference, port):
        if a != b:
            print("DIFF", label, a[:64].hex(), b[:64].hex())
    audio = sum(len(a) for label, a in port if label.startswith("iso "))
    print(f"{len(port) - len(wrong)}/{len(port)} réponses identiques, {audio} octets audio, codes {code_a} {code_b}")
    sys.exit(bool(wrong))


main()
