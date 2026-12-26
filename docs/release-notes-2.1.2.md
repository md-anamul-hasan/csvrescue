## CSVRescue 2.1.2

**Please update if you export to Excel or to Windows-1252, or correct cells by hand.** Earlier versions could lose data in these cases without saying so.

### Fixed
- Characters that the chosen encoding cannot hold are counted over the whole file, before and after saving. Before, only the rows in the preview were checked. UTF-8, the default, was never affected.
- Cells longer than Excel's limit of 32,767 characters are still cut, but now you are told how many, before and after saving.
- Manual corrections stay with their row when you change the delimiter or the empty-line setting. If a corrected cell can no longer be identified, the correction is removed and you are told.
- Formula neutralization also covers the header row.
- Large files no longer freeze the window, and opening or saving a workbook can be cancelled.

### Security
- Updated components with known advisories, and removed an unused permission to open files and addresses.

### Files
| File | Purpose |
|---|---|
| `CSVRescue-Setup-2.1.2.exe` | Installer |
| `CSVRescue-2.1.2-win64-portable.zip` | Portable version |
| `SHA256SUMS.txt` | Checksums for the files above |

Verify a download: `Get-FileHash .\CSVRescue-Setup-2.1.2.exe -Algorithm SHA256` and compare with `SHA256SUMS.txt`.

Builds are not code-signed yet, so Windows SmartScreen may warn about an unknown publisher.

Full list of changes: [CHANGELOG.md](https://github.com/md-anamul-hasan/csvrescue/blob/main/CHANGELOG.md).
