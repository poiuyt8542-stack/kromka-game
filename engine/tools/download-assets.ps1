param(
    [switch]$Force
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$EngineRoot = Split-Path -Parent $PSScriptRoot
$ModelDir = Join-Path $EngineRoot "assets\models"
$TextureDir = Join-Path $EngineRoot "assets\textures"

New-Item -ItemType Directory -Force -Path $ModelDir, $TextureDir | Out-Null

$Assets = @(
    @{ Name = "pine-tree.glb"; Kind = "glb"; Url = "https://mint.gg/free-3d-models/download/pine-tree.glb"; Folder = $ModelDir },
    @{ Name = "oak-tree.glb"; Kind = "glb"; Url = "https://mint.gg/free-3d-models/download/oak-tree.glb"; Folder = $ModelDir },
    @{ Name = "mossy-boulder.glb"; Kind = "glb"; Url = "https://mint.gg/free-3d-models/download/mossy-boulder.glb"; Folder = $ModelDir },
    @{ Name = "roe-deer.glb"; Kind = "glb"; Url = "https://tevy.dev/models/roe-deer/v1/lod0.glb"; Folder = $ModelDir },
    @{ Name = "wolf.glb"; Kind = "glb"; Url = "https://mint.gg/free-3d-models/download/wolf.glb"; Folder = $ModelDir },
    @{ Name = "fog-monster.glb"; Kind = "glb"; Url = "https://mint.gg/free-3d-models/download/scary-monster-creature.glb"; Folder = $ModelDir },

    @{ Name = "forest-ground-diff-4k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_diff_4k.jpg"; Folder = $TextureDir },
    @{ Name = "forest-ground-normal-4k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_nor_gl_4k.jpg"; Folder = $TextureDir },
    @{ Name = "forest-ground-rough-4k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/4k/forrest_ground_01/forrest_ground_01_rough_4k.jpg"; Folder = $TextureDir },

    @{ Name = "wood-planks-diff-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_planks/wood_planks_diff_2k.jpg"; Folder = $TextureDir },
    @{ Name = "wood-planks-normal-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_planks/wood_planks_nor_gl_2k.jpg"; Folder = $TextureDir },
    @{ Name = "wood-planks-rough-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_planks/wood_planks_rough_2k.jpg"; Folder = $TextureDir },

    @{ Name = "stone-wall-diff-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/stone_wall/stone_wall_diff_2k.jpg"; Folder = $TextureDir },
    @{ Name = "stone-wall-normal-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/stone_wall/stone_wall_nor_gl_2k.jpg"; Folder = $TextureDir },
    @{ Name = "stone-wall-rough-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/stone_wall/stone_wall_rough_2k.jpg"; Folder = $TextureDir },

    @{ Name = "wood-floor-diff-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_floor/wood_floor_diff_2k.jpg"; Folder = $TextureDir },
    @{ Name = "wood-floor-normal-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_floor/wood_floor_nor_gl_2k.jpg"; Folder = $TextureDir },
    @{ Name = "wood-floor-rough-2k.jpg"; Kind = "jpg"; Url = "https://dl.polyhaven.org/file/ph-assets/Textures/jpg/2k/wood_floor/wood_floor_rough_2k.jpg"; Folder = $TextureDir }
)

$Failed = @()
foreach ($Asset in $Assets) {
    $Destination = Join-Path $Asset.Folder $Asset.Name

    if ((Test-Path $Destination) -and -not $Force) {
        Write-Host "[skip] $($Asset.Name) already exists"
        continue
    }

    $Temporary = "$Destination.download"
    try {
        Write-Host "[download] $($Asset.Name)"
        Invoke-WebRequest -Uri $Asset.Url -OutFile $Temporary -UseBasicParsing -TimeoutSec 90 -Headers @{ "User-Agent" = "Kromka-Engine-Asset-Downloader/0.2" }

        $Bytes = [System.IO.File]::ReadAllBytes($Temporary)
        if ($Asset.Kind -eq "glb") {
            if ($Bytes.Length -lt 20 -or [System.Text.Encoding]::ASCII.GetString($Bytes, 0, 4) -ne "glTF") {
                throw "Downloaded file does not have a valid GLB header"
            }
        } elseif ($Asset.Kind -eq "jpg") {
            if ($Bytes.Length -lt 4 -or $Bytes[0] -ne 0xFF -or $Bytes[1] -ne 0xD8) {
                throw "Downloaded file does not have a JPEG header"
            }
        }

        Move-Item -Force $Temporary $Destination
        Write-Host "[ok] $($Asset.Name) ($([math]::Round($Bytes.Length / 1MB, 2)) MB)"
    } catch {
        if (Test-Path $Temporary) { Remove-Item -Force $Temporary }
        $Failed += "$($Asset.Name): $($_.Exception.Message)"
        Write-Warning "Could not download $($Asset.Name): $($_.Exception.Message)"
    }
}

Write-Host ""
Write-Host "Asset download finished. Existing files were preserved unless -Force was specified."
if ($Failed.Count -gt 0) {
    Write-Warning "$($Failed.Count) asset(s) failed:"
    $Failed | ForEach-Object { Write-Warning " - $_" }
    exit 1
}
