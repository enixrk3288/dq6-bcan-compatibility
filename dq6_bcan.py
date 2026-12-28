#!/usr/bin/env python3
"""將合法取得的 SFC DQ6 No-Intro 標準日版轉換為 BCAN 相容檔案格式。"""

import argparse
import hashlib
import sys
from pathlib import Path

SOURCE_SIZE = 4194304
SOURCE_SHA256 = "90ba1868f0e75734a19f873401fab515cb945c62cd0ad173f89cf352ab86f29e"
TARGET_SHA256 = "190293fe85ad57a71e97f0de15e147609faa5c612449a3f4818a0cadd51ca67b"
HEADER = bytes.fromhex("00 02 30") + bytes(509)


def convert(rom: bytes) -> bytes:
    """檢查來源及輸出，回傳加上標頭的資料。"""
    if len(rom) != SOURCE_SIZE:
        raise ValueError("原始 ROM 容量錯誤，需為 4,194,304 Bytes。")
    if hashlib.sha256(rom).hexdigest() != SOURCE_SHA256:
        raise ValueError("原始 ROM SHA-256 不符合 No-Intro 標準日版。")
    result = HEADER + rom
    if hashlib.sha256(result).hexdigest() != TARGET_SHA256:
        raise ValueError("輸出 SHA-256 驗證失敗。")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="合法取得的原始 No-Intro 日版 ROM")
    parser.add_argument("--output", type=Path, help="輸出檔案；不覆蓋既有檔案")
    args = parser.parse_args()
    source = args.source
    output = args.output or source.with_name(source.stem + " [BCAN].smc")
    try:
        with source.open("rb") as f:
            rom = f.read(SOURCE_SIZE + 1)
        result = convert(rom)
        with output.open("xb") as f:
            f.write(result)
    except (ValueError, OSError) as exc:
        print("轉換失敗：", exc, file=sys.stderr)
        return 1
    print("轉換成功！")
    print("檔案：", output)
    print("容量：", len(result), "Bytes")
    print("SHA-256：", hashlib.sha256(result).hexdigest())
    return 0


if __name__ == "__main__":
    sys.exit(main())
