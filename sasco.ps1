# Starts the server and the tunnel, and points the fixed link to the address of the tunnel, which changes every time.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

cargo build --release
if ($LASTEXITCODE) { exit 1 }

$log = "$env:TEMP\sasco-tunel.log"
try {
    $server = Start-Process target\release\sasco.exe -NoNewWindow -PassThru
    $tunnel = Start-Process cloudflared 'tunnel --no-autoupdate --url http://localhost:3000' -NoNewWindow -PassThru -RedirectStandardError $log

    while (-not (Select-String 'Registered tunnel' $log -Quiet)) {
        if ($server.HasExited -or $tunnel.HasExited) { throw "O servidor ou o túnel não abriu. Veja $log" }
        Start-Sleep 1
    }
    $url = (Select-String 'https://\S+\.trycloudflare\.com' $log).Matches[0].Value

    npx wrangler@4 deploy --config link\wrangler.toml --var "TUNNEL:$url"
    if ($LASTEXITCODE) { Write-Warning "O link fixo não foi atualizado. Por enquanto, use $url" }

    Write-Host "`nSasco no ar. Ctrl+C desliga."
    Wait-Process -Id $server.Id
} finally {
    $server, $tunnel | Stop-Process -ErrorAction Ignore
}
