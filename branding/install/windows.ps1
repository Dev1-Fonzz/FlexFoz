# Daftar ikon .flx untuk pengguna semasa. Jalankan dari folder branding/install.
$dir = "$env:LOCALAPPDATA\FlexFoz"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item "$PSScriptRoot\..\flx-file.ico" $dir -Force
New-Item -Force "HKCU:\Software\Classes\.flx" -Value "FlexFoz.Source" | Out-Null
New-Item -Force "HKCU:\Software\Classes\FlexFoz.Source" -Value "FlexFoz Source" | Out-Null
New-Item -Force "HKCU:\Software\Classes\FlexFoz.Source\DefaultIcon" -Value "$dir\flx-file.ico" | Out-Null
Write-Host "Siap. Log keluar dan masuk semula jika ikon belum berubah."
