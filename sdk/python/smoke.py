"""CI smoke test (not shipped — pyproject ships only cmd_op.py). On a runner
without cmd_op on PATH, create() triggers auto_install (install.sh on unix,
install.ps1 on Windows), proving the cross-platform provisioning + the pipe
round-trip end to end. Then exercises the newer surfaces: diff, built-in PDF
export, and ServeClient against a spawned `cmd_op serve`. Exits non-zero on any
failure."""
import os
import sys
import time
import tempfile
import subprocess

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmd_op  # noqa: E402

tmp = tempfile.gettempdir()
files = []


def make_xlsx(name, text):
    path = os.path.join(tmp, f"cmd_op-smoke-{name}-{os.getpid()}.xlsx")
    files.append(path)
    d = cmd_op.create(path, "--force")
    d.send({"command": "set", "path": "/Sheet1/A1", "props": {"text": text}})
    d.close()
    return path


def main():
    # --- resident round-trip ------------------------------------------------
    f = os.path.join(tmp, f"cmd_op-smoke-{os.getpid()}.xlsx")
    files.append(f)
    d = cmd_op.create(f, "--force")
    d.send({"command": "set", "path": "/Sheet1/A1", "props": {"text": "smoke-ok"}})
    g = d.send({"command": "get", "path": "/Sheet1/A1"})
    d.close()
    if "smoke-ok" not in str(g):
        print("python SDK smoke FAIL: A1 mismatch", g)
        return 1

    # --- diff: identical vs changed, plus a format mismatch error -----------
    a = make_xlsx("a", "alpha")
    b = make_xlsx("b", "beta")
    same = cmd_op.diff(a, a)
    if not same.get("identical") or same.get("format") != "xlsx":
        print("python SDK smoke FAIL: diff identical mismatch", same)
        return 1
    changed = cmd_op.diff(a, b)
    if changed.get("identical") or changed.get("added", 0) + changed.get("removed", 0) == 0:
        print("python SDK smoke FAIL: diff changed mismatch", changed)
        return 1

    # --- PDF: built-in HTML → Chrome/Edge print path ------------------------
    docx = os.path.join(tmp, f"cmd_op-smoke-{os.getpid()}.docx")
    files.append(docx)
    d = cmd_op.create(docx, "--force")
    d.send({"command": "add", "path": "/body", "type": "paragraph",
            "props": {"text": "pdf smoke"}})
    d.close()
    try:
        cmd_op.diff(a, docx)
        print("python SDK smoke FAIL: diff of xlsx vs docx should have raised")
        return 1
    except cmd_op.CmdOpError as e:
        if e.code != 2:
            print("python SDK smoke FAIL: diff mismatch raised wrong code", e)
            return 1
    pdf = cmd_op.export_pdf(docx)
    files.append(pdf)
    with open(pdf, "rb") as fh:
        if fh.read(5) != b"%PDF-":
            print("python SDK smoke FAIL: pdf export produced no %PDF file", pdf)
            return 1

    # --- serve: health + exec over the local HTTP API -----------------------
    port = 27000 + (os.getpid() % 1000)
    server = subprocess.Popen([cmd_op.cli_path(), "serve", "--port", str(port)],
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    client = cmd_op.ServeClient(url=f"http://127.0.0.1:{port}")
    try:
        up = False
        for _ in range(100):
            try:
                h = client.health()
                up = h.get("ok") is True and h.get("name") == "cmd_op"
                if up:
                    break
            except cmd_op.CmdOpError:
                pass
            time.sleep(0.2)
        if not up:
            print("python SDK smoke FAIL: cmd_op serve did not become healthy")
            return 1
        r = client.exec(["diff", a, b])
        if r.get("exit") != 1 or "xlsx:" not in r.get("stdout", ""):
            print("python SDK smoke FAIL: serve exec diff mismatch", r)
            return 1
        try:
            client.exec(["serve"])
            print('python SDK smoke FAIL: serve exec of "serve" should have failed')
            return 1
        except cmd_op.CmdOpError as e:
            if e.code != 400:
                print("python SDK smoke FAIL: unexpected blocked error", e)
                return 1
    finally:
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill()

    print("python SDK smoke PASS")
    return 0


try:
    code = main()
finally:
    for p in files:
        try:
            os.unlink(p)
        except OSError:
            pass
sys.exit(code)
