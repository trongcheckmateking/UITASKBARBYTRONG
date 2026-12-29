"""Use only after verifying a local build of Engine/smooth.exe."""
from pathlib import Path
import re, hashlib
p=Path(__file__).resolve().with_name("main.cpp")
val=hashlib.sha256((p.parent.parent/"Engine"/"smooth.exe").read_bytes()).digest()
s,n=re.subn(r"static const BYTE expected\[\]\s*=\s*\{[^}]+\};",
            "static const BYTE expected[] = {"+", ".join(f"0x{x:02x}" for x in val)+"};",p.read_text(encoding="utf-8"))
assert n==1
p.write_text(s,encoding="utf-8")
print(val.hex())
