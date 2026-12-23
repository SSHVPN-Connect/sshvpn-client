param(
 [ValidateSet('Fetch','Start','Stop','Apply','Edit','Test','Purge','Remove','Validate','Elevate','State')]
 [string]$Action,
 [ValidatePattern('^[0-9]{1,20}$')][string]$Ticket='0',
 [ValidateSet('Fetch','Start','Stop','Apply','Edit','Test','Purge')][string]$Task='Apply',
 [ValidateRange(0,512)][int]$Index=0,
 [ValidateRange(0,1)][int]$Auto=0,
 [ValidateRange(0,1)][int]$Game=0
)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$base=Join-Path $PSScriptRoot 'Flowseal'
$serviceName='SshTunnelZapret'
$statePath=Join-Path $base 'state.json'
$report=Join-Path $base 'tests.json'
function Save-JsonFile($value,$file) {
    $tmp=$file+'.new'
    [IO.File]::WriteAllText($tmp,(ConvertTo-Json -InputObject $value -Depth 6 -Compress),[Text.UTF8Encoding]::new($false))
    if([IO.File]::Exists($file)){[IO.File]::Replace($tmp,$file,[NullString]::Value)}
    else{[IO.File]::Move($tmp,$file)}
}
function Get-Strategies($dir) {
    Get-ChildItem -LiteralPath $dir -File -Filter 'general*.bat' |
        Where-Object { $_.BaseName -match '^general( \([A-Za-z0-9 _.-]+\))?$' } |
        Sort-Object -Property BaseName
}
$edits=@()
function Domain-Text($text) {
    if($text -isnot [string] -or $text.Length -gt 131072){throw 'Invalid domain list'}
    $domains=foreach($d in ($text -split '\r?\n')){
        if(!$d){continue}
        if($d.Length -gt 253 -or $d -cnotmatch '\A(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\z' -or $d -match '^[0-9.]+$'){throw 'Invalid domain'}
        $d
    }
    if(!$domains){return 'domain.example.abc'}
    return ($domains -join [Environment]::NewLine)
}
function Read-Strategy($file) {
    $lines=[IO.File]::ReadAllLines($file.FullName)
    $found=$false
    $tokens=@('--chdir')
    foreach($line in $lines) {
        if(!$found){
            if($line -notmatch '(?i)^start .*?"%BIN%winws2.exe"\s+(.*)$'){continue}
            $line=$Matches[1]
            $found=$true
        }
        $arg=$line.Trim().TrimEnd('^').Trim()
        if(!$arg){continue}
        $arg=$arg.Replace('%BIN%','.\').Replace('%LUA%','..\lua\').Replace('%LISTS%','..\lists\')
        $range=if($Game){'1024-65535'}else{'12'}
        $arg=$arg.Replace('%GameFilterTCP%',$range).Replace('%GameFilterUDP%',$range).Replace('%GameFilter%',$range)
        $arg=$arg.Replace('%YoutubeWSOptions%','').Replace('%YoutubeWSProfile%','').Trim()
        if(!$arg){continue}
        if(!$arg.StartsWith('--') -or $arg -match '%[A-Za-z]+%'){throw 'Unsupported strategy'}
        $tokens+=$arg
    }
    if(!$found -or $tokens.Count -lt 3){throw 'Unsupported strategy'}
    $argsText=$tokens -join ' '
    $rules=@($edits | Where-Object {$_.strategy -ceq $file.BaseName})
    if(!$rules.Count){return $argsText}
    $active=0
    $blocks=foreach($block in ($argsText -split ' --new ')){
        if($block -match '^--name="([^"]+)"'){
            $name=$Matches[1]
            $rule=$rules | Where-Object {$_.name -ceq $name} | Select-Object -First 1
            if($rule.disabled){continue}
            if($rule.repeats){
                $n=[int]$rule.repeats
                if($n -lt 1 -or $n -gt 32){throw 'Invalid repeat count'}
                $block=$block -replace ':repeats=\d+',(":repeats="+$n)
            }
            $active++
        }
        $block
    }
    if(!$active){throw 'Enable at least one rule'}
    return ($blocks -join ' --new ')
}
if($Action -eq 'Validate') {
    $files=@(Get-Strategies $base)
    if(!$files.Count){throw 'Missing strategies'}
    foreach($file in $files){$null=Read-Strategy $file}
    Write-Output $files.Count
    exit 0
}
if($Action -eq 'Elevate'){
    $params='-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' + $PSCommandPath + '" -Action '+$Task+' -Index '+$Index+' -Auto '+$Auto+' -Game '+$Game
    $params+=' -Ticket '+$Ticket
    try { $process=Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList $params -Verb RunAs -WindowStyle Hidden -PassThru -Wait } catch {
        $e=$_.Exception
        while($e){if($e.NativeErrorCode -eq 1223){exit 1223};$e=$e.InnerException}
        exit 11
    }
    exit $process.ExitCode
}
if($Action -eq 'State'){
    $svc=Get-Service -Name $serviceName -ErrorAction SilentlyContinue
    if($svc -and $svc.Status -eq 'Running'){exit 0}
    exit 1
}
function Report-Step([int]$percent,[string]$message=''){
    Save-JsonFile @{ticket=$Ticket;percent=$percent;message=$message} (Join-Path $base 'progress.json')
}
if($PSScriptRoot -ne (Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'SSH Tunnel')){exit 12}
$mutex=New-Object Threading.Mutex($false,'Global\SSHVPN-Connect.Flowseal.Manager')
if(!$mutex.WaitOne(0)){exit 9}
function Stop-OwnService {
    $svc=Get-Service -Name $serviceName -ErrorAction SilentlyContinue
    if($svc -and $svc.Status -ne 'Stopped'){
        Stop-Service -Name $serviceName -ErrorAction Stop
        $svc.WaitForStatus('Stopped',[timespan]::FromSeconds(12))
    }
}
function Set-Strategy($num,$run) {
    $config=Read-Strategy $files[$num]
    $command='"'+$binary+'" '+$config
    $startup=if($Auto){'Automatic'}else{'Manual'}
    if(Get-Service -Name $serviceName -ErrorAction SilentlyContinue){
        $key='HKLM:\SYSTEM\CurrentControlSet\Services\'+$serviceName
        $item=Get-ItemProperty -LiteralPath $key
        if(!$item.ImagePath.StartsWith('"'+$base+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid service path'}
        $controller=Get-CimInstance Win32_Service -Filter "Name='$serviceName'"
        $res=Invoke-CimMethod -InputObject $controller -MethodName Change -Arguments @{PathName=$command}
        if($res.ReturnValue -ne 0){throw 'Cannot reconfigure service'}
        Set-Service -Name $serviceName -StartupType $startup
    }else{
        $null=New-Service -Name $serviceName -BinaryPathName $command -DisplayName 'SSH Tunnel Zapret' -StartupType $startup
    }
    if($run){
        Start-Service -Name $serviceName
        (Get-Service -Name $serviceName).WaitForStatus('Running',[timespan]::FromSeconds(10))
    }
}
function Measure-Web($url) {
    $reply=& "$env:SystemRoot\System32\curl.exe" -q --silent --noproxy '*' --max-time 5 --connect-timeout 4 --output NUL --write-out '%{http_code} %{time_starttransfer}' $url
    $code=$LASTEXITCODE
    if($code -ne 0){return @{ms=0;reason="curl $code"}}
    if($reply -match '^2\d\d ([\d.]+)$'){
        $ms=[int][Math]::Max(1.0,1000*[double]::Parse($Matches[1],[Globalization.CultureInfo]::InvariantCulture))
        return @{ms=$ms;reason=''}
    }
    if($reply -match '^(\d{3}) '){return @{ms=0;reason="HTTP $($Matches[1])"}}
    return @{ms=0;reason='unknown'}
}
function Measure-Control {
    if(Get-Process -Name 'winws','winws2' -ErrorAction SilentlyContinue){throw 'Zapret is still running'}
    $discord=Measure-Web 'https://discord.com/api/v10/gateway'
    $youtube=Measure-Web 'https://www.youtube.com/generate_204'
    return @{discord=$discord.ms;youtube=$youtube.ms;discord_error=$discord.reason;youtube_error=$youtube.reason}
}
function Clear-ManagedFiles {
    if(!(Test-Path -LiteralPath $base)){return}
    $root=Get-Item -LiteralPath $base -Force
    if($root.FullName -ne [IO.Path]::GetFullPath((Join-Path $PSScriptRoot 'Flowseal')) -or ($root.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Invalid Flowseal directory'}
    $dirs=@(Get-ChildItem -LiteralPath $base -Directory -Force | Where-Object {$_.Name -match '^[a-f0-9]{32}$'})
    foreach($d in $dirs){
        if($d.Parent.FullName -ne $root.FullName -or ($d.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Invalid package directory'}
        if(Get-ChildItem -LiteralPath $d.FullName -Recurse -Force -Attributes ReparsePoint){throw 'Unexpected link in package'}
    }
    foreach($d in $dirs){Remove-Item -LiteralPath $d.FullName -Recurse -Force}
    foreach($file in $report,(Join-Path $base 'progress.json'),$statePath){
        if(Test-Path -LiteralPath $file -PathType Leaf){Remove-Item -LiteralPath $file -Force}
    }
}
try{
    if($Action -in 'Remove','Purge'){
        if(Get-Service -Name $serviceName -ErrorAction SilentlyContinue){
            $svcPath=(Get-ItemProperty -LiteralPath ('HKLM:\SYSTEM\CurrentControlSet\Services\'+$serviceName)).ImagePath
            if(!$svcPath.StartsWith('"'+$base+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid service path'}
        }
        Stop-OwnService
        if(Get-Service -Name $serviceName -ErrorAction SilentlyContinue){
            & "$env:SystemRoot\System32\sc.exe" delete $serviceName |Out-Null
            if($LASTEXITCODE){throw 'Service removal failed'}
        }
        if($Action -eq 'Purge'){Clear-ManagedFiles}
        exit 0
    }
    if($Action -eq 'Stop'){Stop-OwnService; exit 0}
    $svc=Get-Service -Name $serviceName -ErrorAction SilentlyContinue
    $running=$svc -and $svc.Status -eq 'Running'
    if($Action -eq 'Fetch'){
        if($running){exit 7}
        $null=New-Item -ItemType Directory -Force -Path $base
        Report-Step 5
        $dir=Join-Path $base ([guid]::NewGuid().ToString('N'))
        $null=New-Item -ItemType Directory -Path $dir
        $zip=Join-Path $PSScriptRoot 'flowseal-2.0.0.zip'
        if(!(Test-Path -LiteralPath $statePath) -and (Test-Path -LiteralPath $zip)){
            $version='2.0.0'
            $digest='sha256:d684dd566ff286a4c4fc5615e06455058859f01e98142e2853468a9509ac3d70'
        }else{
            Report-Step 10
            [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
            $release=Invoke-RestMethod 'https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest' -TimeoutSec 20
            $version=$release.tag_name
            if($version -notmatch '^\d+\.\d+\.\d+(\.\d+)?$'){throw 'Unknown release'}
            $filename="zapret-discord-youtube-$version.zip"
            $asset=$release.assets | Where-Object name -eq $filename | Select-Object -First 1
            if($asset.digest -notmatch '^sha256:[0-9a-f]{64}$' -or $asset.size -gt 30000000 -or $asset.id -notmatch '^\d+$'){throw 'No release digest'}
            $digest=$asset.digest
            $zip=Join-Path $dir 'release.zip'
            Report-Step 20
            $curl="$env:SystemRoot\System32\curl.exe"
            $opts=@('-q','-fsSL','--proto','=https','--connect-timeout','8','--max-time','75','-o',$zip)
            & $curl @opts "https://github.com/Flowseal/zapret-discord-youtube/releases/download/$version/$filename"
            if($LASTEXITCODE -ne 0){
                Report-Step 30
                & $curl @opts -H 'Accept: application/octet-stream' "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/assets/$($asset.id)?download=1"
                if($LASTEXITCODE -ne 0){throw "GitHub download failed (curl $LASTEXITCODE)"}
            }
        }
        Report-Step 45
        if(('sha256:'+(Get-FileHash $zip -Algorithm SHA256).Hash) -ne $digest){throw 'Invalid digest'}
        Report-Step 60
        Expand-Archive -LiteralPath $zip -DestinationPath $dir
        $path=Join-Path $dir "zapret-discord-youtube-$version"
        if(!(Test-Path -LiteralPath (Join-Path $path 'bin\winws2.exe'))){throw 'Missing engine'}
        Report-Step 80
        $files=@(Get-Strategies $path)
        if(!$files.Count){throw 'No strategies'}
        foreach($file in $files){$null=Read-Strategy $file}
        foreach($list in 'list-general-user.txt','list-exclude-user.txt','ipset-exclude-user.txt'){
            $value=if($list.StartsWith('ipset')){'203.0.113.113/32'}else{'domain.example.abc'}
            $f=Join-Path $path "lists\$list"
            if(!(Test-Path -LiteralPath $f)){[IO.File]::WriteAllText($f,$value+[Environment]::NewLine)}
        }
        $Index=0
        if(Test-Path -LiteralPath $statePath){
            $old=Get-Content -Raw -LiteralPath $statePath -Encoding UTF8 | ConvertFrom-Json
            $edits=@($old.edits | Where-Object {$_})
            $selected=[array]::IndexOf($files.BaseName,$old.names[$old.index])
            if($selected -ge 0){$Index=$selected}
            foreach($list in 'list-general-user.txt','list-exclude-user.txt'){
                $src=Join-Path $old.path "lists\$list"
                if([IO.File]::Exists($src)){[IO.File]::Copy($src,(Join-Path $path "lists\$list"),$true)}
            }
        }
        $binary=Join-Path $path 'bin\winws2.exe'
        if($svc -or $Auto){Set-Strategy $Index $false}
        Report-Step 95
        Save-JsonFile @{names=@($files.BaseName);version=$version;path=$path;index=$Index;game=$Game;auto=$Auto;edits=$edits} $statePath
        Report-Step 100
        exit 0
    }
    $state=Get-Content -Raw -LiteralPath $statePath -Encoding UTF8|ConvertFrom-Json
    $edits=@($state.edits | Where-Object {$_})
    $path=[IO.Path]::GetFullPath($state.path)
    if(!$path.StartsWith($base+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid path'}
    $files=@(Get-Strategies $path)
    $binary=Join-Path $path 'bin\winws2.exe'
    if($Index -ge $files.Count){throw 'No strategy'}
    if(Get-Process -Name 'winws','winws2' -ErrorAction SilentlyContinue |Where-Object {$_.Path -ne $binary}){exit 6}
    if($Action -eq 'Test'){
        Report-Step 0
        $rows=@()
        Save-JsonFile $rows $report
        Stop-OwnService
        try{
            Start-Sleep -Milliseconds 700
            $before=Measure-Control
            for($i=0;$i -lt $files.Count;$i++){
                $child=$null
                $a=$b=@{ms=0;reason='engine'}
                try{
                    $child=Start-Process -FilePath $binary -ArgumentList (Read-Strategy $files[$i]) -WorkingDirectory (Split-Path $binary) -PassThru -WindowStyle Hidden
                    Start-Sleep -Milliseconds 700
                    if(!$child.HasExited){
                        $a=Measure-Web 'https://discord.com/api/v10/gateway'
                        $b=Measure-Web 'https://www.youtube.com/generate_204'
                        if($child.HasExited){$a=$b=@{ms=0;reason='engine'}}
                    }
                }finally{
                    if($child -and !$child.HasExited){$child.Kill();[void]$child.WaitForExit(3000)}
                }
                $rows+=@{before=$before;name=$files[$i].BaseName;discord=$a.ms;youtube=$b.ms;discord_error=$a.reason;youtube_error=$b.reason}
                Save-JsonFile $rows $report
                Report-Step ([Math]::Floor(100*($i+1)/($files.Count+1)))
            }
            Start-Sleep -Milliseconds 700
            $after=Measure-Control
            foreach($row in $rows){$row.after=$after}
            Save-JsonFile $rows $report
            Report-Step 100
        }finally{if($running){Start-Service -Name $serviceName}}
        exit 0
    }
    if($Action -eq 'Edit'){
        $request=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) "ssh-tunnel-edit-$Ticket.json"
        $stream=[IO.File]::OpenRead($request)
        try{
            if($stream.Length -gt 524288){throw 'Editor request too large'}
            $data=[IO.StreamReader]::new($stream,[Text.Encoding]::UTF8).ReadToEnd() | ConvertFrom-Json
        }finally{$stream.Dispose()}
        $selected=$files[$Index].BaseName
        if($data.strategy -cne $selected -or $data.path -ne $path){throw 'Strategy changed. Reopen editor.'}
        $include=Domain-Text $data.include
        $exclude=Domain-Text $data.exclude
        $incFile=Join-Path $path 'lists\list-general-user.txt'
        $excFile=Join-Path $path 'lists\list-exclude-user.txt'
        $oldInc=[IO.File]::ReadAllBytes($incFile)
        $oldExc=[IO.File]::ReadAllBytes($excFile)
        $previous=$edits
        $edits=@($edits | Where-Object {$_.strategy -cne $selected})
        foreach($rule in $data.rules){
            if($rule.name -isnot [string] -or $rule.name -cnotmatch '\A[A-Za-z0-9 _.-]{1,80}\z'){throw 'Invalid rule'}
            $edits+=@{strategy=$selected;name=$rule.name;disabled=[bool]$rule.disabled;repeats=[int]$rule.repeats}
        }
        $null=Read-Strategy $files[$Index]
    }
    Stop-OwnService
    try{
        if($Action -eq 'Edit'){
            [IO.File]::WriteAllText($incFile,$include+[Environment]::NewLine)
            [IO.File]::WriteAllText($excFile,$exclude+[Environment]::NewLine)
            $state | Add-Member -Force NoteProperty edits $edits
            if([IO.File]::Exists($report)){[IO.File]::Delete($report)}
        }
        Set-Strategy $Index ($running -or $Action -eq 'Start')
        $state.index=$Index;$state.auto=$Auto;$state.game=$Game
        Save-JsonFile $state $statePath
    }catch{
        Stop-OwnService
        if($Action -eq 'Edit'){
            $edits=$previous
            [IO.File]::WriteAllBytes($incFile,$oldInc)
            [IO.File]::WriteAllBytes($excFile,$oldExc)
        }
        $state=Get-Content -Raw -LiteralPath $statePath -Encoding UTF8|ConvertFrom-Json
        $Auto=$state.auto;$Game=$state.game
        Set-Strategy $state.index $running
        throw
    }
 }catch{
    $reason=$_.Exception.Message
    try{Report-Step -1 $reason}catch{}
    exit 13
}finally{
    $mutex.ReleaseMutex()
    $mutex.Dispose()
}
