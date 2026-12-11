# Pitypleasure network setup for Windows.
#   network.ps1 -Mode Apply    send every lookup to the local filter, for every adapter (now and future)
#   network.ps1 -Mode Restore  undo exactly what Apply did
param([Parameter(Mandatory)][ValidateSet('Apply', 'Restore')][string]$Mode, [string]$InstallDir)
$ErrorActionPreference = 'Continue'
$Group = 'Pitypleasure'
$Data = Join-Path $env:ProgramData 'Pitypleasure'

# Browser policies: keep browsers on the system resolver and on SafeSearch.
$Policies = @(
    @{ Key = 'HKLM:\SOFTWARE\Policies\Google\Chrome'; Values = @{ DnsOverHttpsMode = 'off'; ForceGoogleSafeSearch = 1; ForceYouTubeRestrict = 2 } },
    @{ Key = 'HKLM:\SOFTWARE\Policies\Microsoft\Edge'; Values = @{ DnsOverHttpsMode = 'off'; ForceGoogleSafeSearch = 1; ForceYouTubeRestrict = 2; ForceBingSafeSearch = 2 } },
    @{ Key = 'HKLM:\SOFTWARE\Policies\BraveSoftware\Brave'; Values = @{ DnsOverHttpsMode = 'off'; ForceGoogleSafeSearch = 1; ForceYouTubeRestrict = 2 } },
    @{ Key = 'HKLM:\SOFTWARE\Policies\Mozilla\Firefox\DNSOverHTTPS'; Values = @{ Enabled = 0; Locked = 1 } }
)

# Port 53 may only go to this computer or to Cloudflare for Families (itself an adult filter).
$NotFilter4 = @('0.0.0.0-1.0.0.2', '1.0.0.4-1.1.1.2', '1.1.1.4-126.255.255.255', '128.0.0.0-255.255.255.255')
$NotFilter6 = @('::', '::2-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff')

New-Item -ItemType Directory -Force -Path $Data | Out-Null
Start-Transcript -Path (Join-Path $Data 'network.log') -Append | Out-Null

if ($Mode -eq 'Apply') {
    # Only SYSTEM and Administrators may change the saved state.
    icacls $Data /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX' | Out-Null

    # One rule for the root of all names: every adapter, including ones added later.
    Get-DnsClientNrptRule | Where-Object Comment -eq $Group | ForEach-Object { Remove-DnsClientNrptRule -Name $_.Name -Force }
    Add-DnsClientNrptRule -Namespace '.' -NameServers '127.0.0.1' -Comment $Group | Out-Null

    Remove-NetFirewallRule -Group $Group -ErrorAction SilentlyContinue
    foreach ($proto in 'UDP', 'TCP') {
        New-NetFirewallRule -Group $Group -DisplayName "Pitypleasure: DNS only through the filter ($proto)" -Direction Outbound `
            -Action Block -Protocol $proto -RemotePort 53 -RemoteAddress ($NotFilter4 + $NotFilter6) | Out-Null
        New-NetFirewallRule -Group $Group -DisplayName "Pitypleasure: no private DNS ($proto 853)" -Direction Outbound `
            -Action Block -Protocol $proto -RemotePort 853 | Out-Null
    }

    foreach ($p in $Policies) {
        New-Item -Path $p.Key -Force | Out-Null
        foreach ($name in $p.Values.Keys) {
            $v = $p.Values[$name]
            $type = if ($v -is [string]) { 'String' } else { 'DWord' }
            New-ItemProperty -Path $p.Key -Name $name -Value $v -PropertyType $type -Force | Out-Null
        }
    }

    if ($InstallDir) {
        $path = [Environment]::GetEnvironmentVariable('Path', 'Machine')
        if (($path -split ';') -notcontains $InstallDir) {
            [Environment]::SetEnvironmentVariable('Path', "$path;$InstallDir", 'Machine')
        }
    }
} else {
    Get-DnsClientNrptRule | Where-Object Comment -eq $Group | ForEach-Object { Remove-DnsClientNrptRule -Name $_.Name -Force }
    Remove-NetFirewallRule -Group $Group -ErrorAction SilentlyContinue
    foreach ($p in $Policies) {
        foreach ($name in $p.Values.Keys) { Remove-ItemProperty -Path $p.Key -Name $name -ErrorAction SilentlyContinue }
    }
    if ($InstallDir) {
        $path = [Environment]::GetEnvironmentVariable('Path', 'Machine')
        $kept = ($path -split ';') | Where-Object { $_ -and $_ -ne $InstallDir }
        [Environment]::SetEnvironmentVariable('Path', ($kept -join ';'), 'Machine')
    }
}
Clear-DnsClientCache
Stop-Transcript | Out-Null
