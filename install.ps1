<#
.SYNOPSIS
Install aseprite-mcp-rust from GitHub Releases on Windows.

.DESCRIPTION
Run in PowerShell:

  powershell -ExecutionPolicy Bypass -c "irm https://github.com/asugan/aseprite-mcp-rust/releases/latest/download/install.ps1 | iex"

Downloads the Windows x64 archive, verifies its SHA-256 checksum, copies aseprite-mcp-rust.exe
into the install folder, adds that folder to your user PATH and runs `aseprite-mcp-rust --check`.

Options can also be set with environment variables: ASEPRITE_MCP_VERSION,
ASEPRITE_MCP_INSTALL_DIR and ASEPRITE_MCP_NO_MODIFY_PATH=1. ASEPRITE_MCP_DOWNLOAD_URL replaces
the GitHub download folder (it must hold the archive and SHA256SUMS), for mirrors and testing.

.PARAMETER Version
Release to install, e.g. v0.1.0. Default: latest.

.PARAMETER InstallDir
Where to put the executable. Default: %USERPROFILE%\.local\bin.

.PARAMETER NoModifyPath
Do not add the install folder to the user PATH.
#>
param(
    [string]$Version = $env:ASEPRITE_MCP_VERSION,
    [string]$InstallDir = $env:ASEPRITE_MCP_INSTALL_DIR,
    [switch]$NoModifyPath = ($env:ASEPRITE_MCP_NO_MODIFY_PATH -eq '1')
)

# Everything runs inside functions so that `irm | iex` leaves the caller's session settings alone,
# and errors are thrown instead of calling `exit`, which would close that session.

function Get-Sha256Entry([string]$SumsFile, [string]$FileName) {
    foreach ($Line in Get-Content -LiteralPath $SumsFile) {
        $Parts = $Line.Trim() -split '\s+', 2
        if ($Parts.Count -eq 2 -and $Parts[1].TrimStart('*') -eq $FileName) {
            return $Parts[0].ToLowerInvariant()
        }
    }
    return $null
}

function Add-UserPath([string]$Dir) {
    # Read and write the registry value directly: [Environment]::SetEnvironmentVariable would
    # expand entries such as %USERPROFILE%\bin and store the result as plain text.
    $Key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    try {
        $Current = [string]$Key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $Entries = @($Current -split ';' | Where-Object { $_ })
        foreach ($Entry in $Entries) {
            if ([Environment]::ExpandEnvironmentVariables($Entry).TrimEnd('\') -ieq $Dir.TrimEnd('\')) {
                return $false
            }
        }
        $Key.SetValue('Path', (($Entries + $Dir) -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)
    } finally {
        $Key.Close()
    }
    # Setting any user variable broadcasts WM_SETTINGCHANGE, so new terminals see the new PATH.
    [Environment]::SetEnvironmentVariable('ASEPRITE_MCP_INSTALLER', '1', 'User')
    [Environment]::SetEnvironmentVariable('ASEPRITE_MCP_INSTALLER', $null, 'User')
    return $true
}

function Install-AsepriteMcp([string]$Version, [string]$InstallDir, [bool]$NoModifyPath) {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'  # Windows PowerShell downloads slowly with a progress bar
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $Repo = 'asugan/aseprite-mcp-rust'
    $Name = 'aseprite-mcp-rust'
    $Target = 'x86_64-pc-windows-msvc'
    $Archive = "$Name-$Target.zip"

    $Arch = $env:PROCESSOR_ARCHITEW6432
    if (-not $Arch) { $Arch = $env:PROCESSOR_ARCHITECTURE }
    if ($Arch -eq 'ARM64') {
        Write-Warning 'Installing the x64 build. On Windows on ARM it runs under x64 emulation (Windows 11).'
    } elseif ($Arch -ne 'AMD64') {
        throw "No prebuilt binary for $Arch Windows. Build from source: cargo install --git https://github.com/$Repo --locked"
    }

    if (-not $Version) { $Version = 'latest' }
    if ($Version -ne 'latest' -and -not $Version.StartsWith('v')) { $Version = "v$Version" }
    if ($env:ASEPRITE_MCP_DOWNLOAD_URL) {
        $Base = $env:ASEPRITE_MCP_DOWNLOAD_URL.TrimEnd('/')
    } elseif ($Version -eq 'latest') {
        $Base = "https://github.com/$Repo/releases/latest/download"
    } else {
        $Base = "https://github.com/$Repo/releases/download/$Version"
    }
    if (-not $InstallDir) { $InstallDir = Join-Path $HOME '.local\bin' }

    $Temp = Join-Path ([IO.Path]::GetTempPath()) ("$Name-" + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $Temp | Out-Null
    try {
        $ArchivePath = Join-Path $Temp $Archive
        $SumsPath = Join-Path $Temp 'SHA256SUMS'
        Write-Host "Downloading $Archive ($Version)"
        foreach ($Download in @(@("$Base/$Archive", $ArchivePath), @("$Base/SHA256SUMS", $SumsPath))) {
            try {
                Invoke-WebRequest -UseBasicParsing -Uri $Download[0] -OutFile $Download[1]
            } catch {
                throw "Could not download $($Download[0]). Check the version and your connection. ($($_.Exception.Message))"
            }
        }

        $Expected = Get-Sha256Entry $SumsPath $Archive
        if (-not $Expected) { throw "SHA256SUMS has no entry for $Archive" }
        $Actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $ArchivePath).Hash.ToLowerInvariant()
        if ($Actual -ne $Expected) { throw "Checksum mismatch for ${Archive}: expected $Expected, got $Actual" }
        Write-Host 'Checksum verified'

        Expand-Archive -LiteralPath $ArchivePath -DestinationPath $Temp -Force
        $Source = Join-Path $Temp "$Name-$Target\$Name.exe"
        if (-not (Test-Path -LiteralPath $Source)) { throw "$Archive does not contain $Name.exe" }

        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
        $InstallDir = (Resolve-Path -LiteralPath $InstallDir).ProviderPath
        $Dest = Join-Path $InstallDir "$Name.exe"

        # Windows cannot overwrite a running executable but can rename it, so move the old one
        # aside first. Leftovers from earlier updates are removed once they are no longer running.
        Get-ChildItem -LiteralPath $InstallDir -Filter "$Name.exe.*.old" -ErrorAction SilentlyContinue |
            Remove-Item -Force -ErrorAction SilentlyContinue
        $Old = $null
        if (Test-Path -LiteralPath $Dest) {
            $Old = "$Dest." + [Guid]::NewGuid().ToString('N').Substring(0, 8) + '.old'
            Move-Item -LiteralPath $Dest -Destination $Old
        }
        try {
            Copy-Item -LiteralPath $Source -Destination $Dest
        } catch {
            if ($Old) { Move-Item -LiteralPath $Old -Destination $Dest -Force }
            throw "Cannot write $Dest. ($($_.Exception.Message))"
        }
        if ($Old) { Remove-Item -LiteralPath $Old -Force -ErrorAction SilentlyContinue }
    } finally {
        Remove-Item -LiteralPath $Temp -Recurse -Force -ErrorAction SilentlyContinue
    }

    $Installed = & $Dest --version
    if ($LASTEXITCODE -ne 0) { throw "$Dest was installed but does not run" }
    Write-Host "Installed $Installed to $Dest"

    if (-not $NoModifyPath) {
        if (Add-UserPath $InstallDir) {
            Write-Host "Added $InstallDir to your user PATH. Open a new terminal to use it."
        }
        if (-not (($env:Path -split ';') -contains $InstallDir)) { $env:Path = "$InstallDir;$env:Path" }
    }

    Write-Host ''
    & $Dest --check
    $CheckFailed = $LASTEXITCODE -ne 0
    Write-Host ''
    if ($CheckFailed) {
        Write-Host "$Name is installed, but the check above failed. Install Aseprite, or set"
        Write-Host "ASEPRITE_PATH to its executable in your MCP client's settings, then run:"
        Write-Host "  & '$Dest' --check"
    } else {
        Write-Host 'Next, add the server to your MCP client. For Claude Code:'
        Write-Host "  claude mcp add aseprite -- '$Dest'"
    }
    Write-Host ''
    Write-Host "Other clients: https://github.com/$Repo/blob/main/docs/clients.md"
    # A failed check is not an installer failure.
    $global:LASTEXITCODE = 0
}

Install-AsepriteMcp -Version $Version -InstallDir $InstallDir -NoModifyPath $NoModifyPath.IsPresent
