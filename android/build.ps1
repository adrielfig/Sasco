<#
.SYNOPSIS
  Makes public/sasco.apk, which the website offers to those who enter from an Android phone.
.EXAMPLE
  pwsh android/build.ps1 sasco.example.workers.dev
#>
#Requires -Version 7
param([Parameter(Mandatory)][string]$Site)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot

$sdk = $env:ANDROID_HOME ?? "$env:LOCALAPPDATA\Android\Sdk"
$java = $env:JAVA_HOME ?? "$env:ProgramFiles\Android\Android Studio\jbr"
$env:JAVA_HOME = $java
$tools = (Get-ChildItem $sdk\build-tools | Sort-Object { [version]$_.Name } | Select-Object -Last 1).FullName
$platform = (Get-ChildItem $sdk\platforms\*\android.jar | Where-Object { $_.Directory.Name -match '^android-[\d.]+$' } |
    Sort-Object { [double]($_.Directory.Name -replace 'android-') } | Select-Object -Last 1).FullName
$ndk = (Get-ChildItem $sdk\ndk | Sort-Object { [version]$_.Name } | Select-Object -Last 1).FullName
$clang = "$ndk\toolchains\llvm\prebuilt\windows-x86_64\bin"

$out = 'target\apk'
if (Test-Path $out) { Remove-Item $out -Recurse }
New-Item -ItemType Directory "$out\gen", "$out\classes", "$out\res\values" | Out-Null

# Rust. x86_64 is for the emulator and Chromebooks.
$targets = @{ 'aarch64-linux-android' = 'arm64-v8a'; 'x86_64-linux-android' = 'x86_64' }
foreach ($target in $targets.Keys) {
    $name = $target -replace '-', '_'
    Set-Item "env:CARGO_TARGET_$($name.ToUpper())_LINKER" "$clang\${target}29-clang.cmd"
    Set-Item "env:CC_$name" "$clang\${target}29-clang.cmd"
    Set-Item "env:AR_$name" "$clang\llvm-ar.exe"
    cargo build --release --target $target
    New-Item -ItemType Directory "$out\lib\$($targets[$target])" | Out-Null
    Copy-Item "target\$target\release\libsasco.so" "$out\lib\$($targets[$target])"
}

# Java and resources
Set-Content $out\res\values\host.xml "<resources><string name=`"host`">$Site</string></resources>"
& $tools\aapt2 compile --dir res -o $out\res.zip
& $tools\aapt2 compile --dir $out\res -o $out\host.zip
$version = (Select-String '^version = "(.+)"' Cargo.toml).Matches[0].Groups[1].Value
$code = [version]$version | ForEach-Object { $_.Major * 10000 + $_.Minor * 100 + $_.Build }
& $tools\aapt2 link $out\res.zip $out\host.zip -I $platform --manifest AndroidManifest.xml --version-name $version --version-code $code --java $out\gen -o $out\app.zip
$sources = (Get-ChildItem java, $out\gen -Recurse -Filter *.java).FullName
& $java\bin\javac -encoding UTF-8 -source 17 -target 17 '-Xlint:-options,-deprecation' -classpath $platform -d $out\classes $sources
& $tools\d8.bat --release --min-api 29 --lib $platform --output $out (Get-ChildItem $out\classes -Recurse -Filter *.class).FullName
& $java\bin\jar --update --no-manifest --file $out\app.zip -C $out classes.dex -C $out lib

# Android only updates an app signed with the same key: keep a copy of this file.
$password = 'sasco-android'
if (-not (Test-Path sasco.keystore)) {
    & $java\bin\keytool -genkeypair -keystore sasco.keystore -storepass $password -alias sasco -dname 'CN=Sasco' -keyalg RSA -keysize 2048 -validity 10000
}
& $tools\zipalign -f -P 16 4 $out\app.zip ..\public\sasco.apk
& $tools\apksigner.bat sign --ks sasco.keystore --ks-pass pass:$password ..\public\sasco.apk
Remove-Item ..\public\sasco.apk.idsig -ErrorAction Ignore

# Lets Android open the links of the rooms straight in the app
$certificate = & $java\bin\keytool -list -v -keystore sasco.keystore -storepass $password -J'-Duser.language=en'
$fingerprint = ($certificate | Select-String 'SHA256: (\S+)').Matches[0].Groups[1].Value
$link = @{
    relation = @('delegate_permission/common.handle_all_urls')
    target = @{ namespace = 'android_app'; package_name = 'app.sasco'; sha256_cert_fingerprints = @($fingerprint) }
}
New-Item -ItemType Directory ..\public\.well-known -Force | Out-Null
ConvertTo-Json @($link) -Depth 4 | Set-Content ..\public\.well-known\assetlinks.json
Write-Host 'Pronto: public/sasco.apk'
