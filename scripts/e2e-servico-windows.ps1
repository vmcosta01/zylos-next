# F20 (aceite no Windows): instala o zylos-daemon como serviço do sistema com uma conta de
# usuário comum (não LocalSystem), inicia, confere o gateway, mata o gateway e espera ele
# voltar, para o serviço (o SCM manda Stop: o gateway tem de sair limpo) e remove.
# Precisa de administrador (o runner windows-latest tem). Uso: e2e-servico-windows.ps1 <pasta dos binários>
param([string]$Bin = "target\debug")
$ErrorActionPreference = "Stop"

$conta = "zylosci"
$senha = "Zy!" + [guid]::NewGuid().ToString("N").Substring(0, 16)
net user $conta $senha /add /y | Out-Null
$dir = "C:\zylos-ci"
New-Item -ItemType Directory $dir -Force | Out-Null
Copy-Item "$Bin\zylos-daemon.exe", "$Bin\zylos-gateway.exe" $dir
icacls $dir /grant "${conta}:(OI)(CI)RX" | Out-Null
$daemon = "$dir\zylos-daemon.exe"

function Esperar([int]$segundos, [scriptblock]$cond) {
  $fim = (Get-Date).AddSeconds($segundos)
  while ((Get-Date) -lt $fim) { if (& $cond) { return $true }; Start-Sleep -Milliseconds 500 }
  return $false
}
function Anuncio {
  $p = Get-ChildItem C:\Users -Directory -Filter "$conta*" -ErrorAction SilentlyContinue |
    ForEach-Object { Join-Path $_.FullName ".zylos\gateway.json" } |
    Where-Object { Test-Path $_ } | Select-Object -First 1
  if ($p) { try { return Get-Content $p -Raw | ConvertFrom-Json } catch { return $null } }
  return $null
}
function Mostrar-Log {
  Get-ChildItem C:\Users -Directory -Filter "$conta*" | ForEach-Object {
    Get-ChildItem (Join-Path $_.FullName ".zylos\logs") -Filter "daemon*" -ErrorAction SilentlyContinue |
      ForEach-Object { Write-Host "--- $($_.FullName)"; Get-Content $_.FullName -Tail 60 }
  }
}

try {
  Write-Host "1. instalar com a conta .\$conta"
  $senha | & $daemon instalar --senha-da-entrada --conta ".\$conta"
  if ($LASTEXITCODE) { throw "instalar falhou" }
  sc.exe qc zylos
  & $daemon iniciar
  if ($LASTEXITCODE) { throw "iniciar falhou" }

  Write-Host "2. o serviço sobe o gateway e anuncia"
  if (-not (Esperar 240 { $null -ne (Anuncio) })) { throw "gateway.json não apareceu" }
  $g = Anuncio
  Invoke-WebRequest "http://127.0.0.1:$($g.porta)/api/v1/health" -UseBasicParsing | Out-Null
  Write-Host "   porta $($g.porta), pid $($g.pid), health ok"

  Write-Host "3. matar o gateway: o serviço sobe outro"
  Stop-Process -Id $g.pid -Force
  if (-not (Esperar 120 { $a = Anuncio; $a -and $a.pid -ne $g.pid })) { throw "não voltou" }
  $g2 = Anuncio
  Write-Host "   voltou com o pid $($g2.pid)"
  & $daemon estado

  Write-Host "3b. gateway congelado: a sentinela percebe em dois ciclos (C17)"
  Add-Type -Namespace Zylos -Name Nt -MemberDefinition @"
[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(IntPtr h);
[DllImport("ntdll.dll")] public static extern int NtResumeProcess(IntPtr h);
"@
  $congelado = Get-Process -Id $g2.pid
  if ([Zylos.Nt]::NtSuspendProcess($congelado.Handle) -ne 0) { throw "não congelei o gateway" }
  $viu = Esperar 90 { $null -ne (Get-ChildItem C:\Users -Directory -Filter "$conta*" |
      ForEach-Object { Join-Path $_.FullName ".zylos\sentinela-gateway.json" } |
      Where-Object { Test-Path $_ }) }
  [Zylos.Nt]::NtResumeProcess($congelado.Handle) | Out-Null
  if (-not $viu) { throw "a sentinela não percebeu o gateway congelado" }
  # A caixa na tela depende da sessão aberta no runner: o log diz se apareceu.
  Get-ChildItem C:\Users -Directory -Filter "$conta*" | ForEach-Object {
    Get-ChildItem (Join-Path $_.FullName ".zylos\logs") -Filter "daemon*" -ErrorAction SilentlyContinue |
      Select-String "sentinela" | ForEach-Object { Write-Host "   $($_.Line)" }
  }
  if (-not (Esperar 60 { $a = Anuncio; try { (Invoke-WebRequest "http://127.0.0.1:$($a.porta)/api/v1/health" -UseBasicParsing -TimeoutSec 5).StatusCode -eq 200 } catch { $false } })) { throw "o gateway não voltou a responder" }
  $g2 = Anuncio

  Write-Host "4. parar o serviço: o gateway sai e o gateway.json some"
  & $daemon parar
  if (-not (Esperar 60 { (Get-Service zylos).Status -eq "Stopped" })) { throw "o serviço não parou" }
  if (-not (Esperar 30 { $null -eq (Get-Process -Id $g2.pid -ErrorAction SilentlyContinue) })) { throw "o gateway ficou rodando" }
  if (-not (Esperar 10 { $null -eq (Anuncio) })) { throw "gateway.json ficou" }

  Write-Host "5. remover"
  & $daemon remover
  if ($LASTEXITCODE) { throw "remover falhou" }
  if (Get-Service zylos -ErrorAction SilentlyContinue) { throw "o serviço continua instalado" }
  Write-Host "OK: serviço do Windows de ponta a ponta"
} catch {
  Mostrar-Log
  & $daemon remover 2>$null
  throw
} finally {
  net user $conta /delete | Out-Null
}
