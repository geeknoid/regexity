#!/usr/bin/env python3
"""Install pinned official Valgrind binaries inside this checkout without root.

Alternative to the source build in setup-instruction-tools.sh on minimal Linux
containers. Requires x86-64 Linux, curl, ar, tar and the system libzstd.
"""

import argparse
import ctypes
import ctypes.util
import hashlib
import json
from pathlib import Path
import platform
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = "valgrind_3.26.0-0ubuntu1_amd64.deb"
URL = "https://archive.ubuntu.com/ubuntu/pool/main/v/valgrind/" + PACKAGE
SHA256 = "70b10c31307700a388262baa9cff7a3b27814a9716b6f19e8f748a56bcbfa442"


def extract(output):
    output = output.resolve()
    if not output.is_relative_to(ROOT / "target"):
        raise ValueError("installation must remain under this checkout's target directory")
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise ValueError("this package is only for x86-64 Linux")
    output.mkdir(parents=True, exist_ok=True)
    package = output / PACKAGE
    if not package.exists():
        temporary = package.with_suffix(".part")
        subprocess.run(["curl", "--fail", "--location", "--max-time", "120",
                        "--output", str(temporary), URL], check=True)
        temporary.replace(package)
    if hashlib.sha256(package.read_bytes()).hexdigest() != SHA256:
        raise ValueError("Valgrind package checksum mismatch")

    library = ctypes.util.find_library("zstd")
    if library is None:
        raise RuntimeError("system libzstd is required to decompress the official package")
    zstd = ctypes.CDLL(library)
    data = subprocess.check_output(["ar", "p", str(package), "data.tar.zst"])
    zstd.ZSTD_decompressBound.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    zstd.ZSTD_decompressBound.restype = ctypes.c_uint64
    size = zstd.ZSTD_decompressBound(data, len(data))
    if not 0 < size <= 512 * 1024 * 1024:
        raise ValueError(f"invalid package decompression bound: {size}")
    buffer = ctypes.create_string_buffer(size)
    zstd.ZSTD_decompress.argtypes = [
        ctypes.c_void_p, ctypes.c_size_t, ctypes.c_void_p, ctypes.c_size_t]
    zstd.ZSTD_decompress.restype = ctypes.c_size_t
    written = zstd.ZSTD_decompress(buffer, size, data, len(data))
    zstd.ZSTD_isError.argtypes = [ctypes.c_size_t]
    zstd.ZSTD_isError.restype = ctypes.c_uint
    if zstd.ZSTD_isError(written) or written > size:
        raise RuntimeError("official Valgrind package decompression failed")
    subprocess.run(["tar", "--no-same-owner", "-xf", "-", "-C", str(output)],
                   input=buffer.raw[:written], check=True)
    executable = output / "usr/bin/valgrind"
    return {
        "package_url": URL, "package_sha256": SHA256,
        "executable": str(executable),
        "executable_sha256": hashlib.sha256(executable.read_bytes()).hexdigest(),
        "environment": {
            "PATH_prepend": str(output / "usr/bin"),
            "VALGRIND_LIB": str(output / "usr/libexec/valgrind"),
            "GUNGRAUN_ENVS": "VALGRIND_LIB",
        },
        "qualification": "Version and functional Callgrind smoke still required; "
                         "this installs no gungraun-runner and certifies no benchmark.",
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path,
                        default=ROOT / "target/tools/valgrind-package")
    print(json.dumps(extract(parser.parse_args().output), sort_keys=True))
