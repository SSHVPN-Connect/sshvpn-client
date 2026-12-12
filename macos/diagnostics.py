import sys
import sysconfig
import zipfile
from pathlib import Path
src = Path(sysconfig.get_path("purelib"))
dst = Path(sys.argv[1])
packages = {"rkn_checker", "requests", "urllib3", "charset_normalizer", "idna", "certifi"}
with zipfile.ZipFile(dst / "remote.zip", "w", zipfile.ZIP_DEFLATED) as z:
    for name in packages:
        for path in (src / name).rglob("*"):
            if path.suffix in {".pem", ".py"}:
                z.write(path, path.relative_to(src).as_posix())
    assert "rkn_checker/__main__.py" in z.namelist()
for dist in src.glob("*.dist-info"):
    name = dist.name.split("-")[0]
    if name in packages | {"rkn_block_checker"}:
        for path in dist.rglob("*"):
            if path.is_file() and ("license" in path.name.lower() or "notice" in path.name.lower()):
                (dst / (name + "-" + path.name)).write_bytes(path.read_bytes())
