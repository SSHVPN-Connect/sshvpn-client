$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    python -m venv target/extras/build-env
    if ($LASTEXITCODE) { throw 'Python venv failed' }
    $python = 'target/extras/build-env/Scripts/python.exe'
    & $python -m pip install --disable-pip-version-check rkn-block-checker==0.6.0 pyinstaller==6.22.3
    if ($LASTEXITCODE) { throw 'Diagnostics dependencies failed' }
    @'
from pathlib import Path
import zipfile
base=Path("target/extras/build-env/Lib/site-packages")
dst=Path("target/awg/payload/diagnostics")
dst.mkdir(parents=True,exist_ok=True)
with zipfile.ZipFile(dst/"remote.zip","w",zipfile.ZIP_DEFLATED) as z:
 for name in ['rkn_checker','requests','urllib3','charset_normalizer','idna','certifi']:
  for f in (base/name).rglob('*'):
   if f.suffix in ['.py','.pem']: z.write(f,f.relative_to(base).as_posix())
 for d in base.glob("*.dist-info"):
  if d.name.split('-')[0] in ['rkn_block_checker','requests','urllib3','charset_normalizer','idna','certifi']:
   for f in d.rglob('*'):
    if f.is_file() and ('license' in str(f).lower() or 'copying' in str(f).lower()):
     (dst/(d.name.split('-')[0]+'-'+f.name+'.txt')).write_bytes(f.read_bytes())
Path('target/extras/check.py').write_bytes(Path('installer/rkn-progress.py').read_bytes())

'@ | & $python -
    if ($LASTEXITCODE) { throw 'Remote bundle failed' }
    & $python -m PyInstaller --clean --noconfirm --onefile --console --noupx --name rkn-check --specpath target/extras --workpath target/extras/work --distpath target/awg/payload/diagnostics target/extras/check.py
    if ($LASTEXITCODE) { throw 'Diagnostics build failed' }
    & ./target/awg/payload/diagnostics/rkn-check.exe --help
    if ($LASTEXITCODE) { throw 'Diagnostics smoke test failed' }
} finally {
    Pop-Location
}