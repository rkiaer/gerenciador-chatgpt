<#
.SYNOPSIS
  Abre o ChatGPT Desktop (Microsoft Store) com uma conta separada.
.DESCRIPTION
  Cada conta tem a própria pasta em %USERPROFILE%\.chatgpt-contas\<conta>,
  com login, conversas locais do Codex e cookies isolados.
  A janela normal do ChatGPT e a pasta ~\.codex não são alteradas.
  Sem o nome da conta, lista as contas já criadas.
.EXAMPLE
  .\abrir-chatgpt.ps1 trabalho
#>
param(
    [ValidatePattern('^[A-Za-z0-9][A-Za-z0-9_-]*$')]
    [string]$Conta
)
$ErrorActionPreference = 'Stop'
$raiz = Join-Path $HOME '.chatgpt-contas'

if (-not $Conta) {
    'Uso: .\abrir-chatgpt.ps1 <conta>'
    $contas = @(Get-ChildItem $raiz -Directory -ErrorAction Ignore)
    if ($contas) { 'Contas criadas:'; $contas | ForEach-Object { "  $($_.Name)" } }
    return
}

# A pasta do app muda a cada atualização; por isso é localizada sempre.
$app = Get-AppxPackage -Name OpenAI.Codex | Select-Object -First 1
if (-not $app) { throw 'ChatGPT Desktop (Microsoft Store) não está instalado.' }
$exe = Join-Path $app.InstallLocation 'app\ChatGPT.exe'
if (-not (Test-Path $exe)) { throw "Executável não encontrado: $exe" }

$dados  = Join-Path $raiz "$Conta\codex"
$perfil = Join-Path $raiz "$Conta\perfil"
New-Item -ItemType Directory -Force $dados, $perfil | Out-Null

# O app herda as variáveis; o terminal volta ao estado anterior no final.
$antes = $env:CODEX_HOME, $env:CODEX_ELECTRON_USER_DATA_PATH
try {
    $env:CODEX_HOME = $dados
    $env:CODEX_ELECTRON_USER_DATA_PATH = $perfil
    Start-Process $exe -ArgumentList "--user-data-dir=`"$perfil`""
} finally {
    $env:CODEX_HOME, $env:CODEX_ELECTRON_USER_DATA_PATH = $antes
}
"ChatGPT aberto com a conta '$Conta'."
