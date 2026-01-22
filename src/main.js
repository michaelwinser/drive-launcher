const { invoke } = window.__TAURI__.core;

const drivePathInput = document.getElementById('drivePath');
const filePathInput = document.getElementById('filePath');
const launchBtn = document.getElementById('launchBtn');
const resultDiv = document.getElementById('result');

// Load saved drive path from localStorage
const savedDrivePath = localStorage.getItem('driveMountPath');
if (savedDrivePath) {
    drivePathInput.value = savedDrivePath;
}

launchBtn.addEventListener('click', async () => {
    const drivePath = drivePathInput.value.trim();
    const filePath = filePathInput.value.trim();

    if (!drivePath) {
        showResult('Please enter the Google Drive mount path', false);
        return;
    }

    if (!filePath) {
        showResult('Please enter a file path', false);
        return;
    }

    // Save drive path for next time
    localStorage.setItem('driveMountPath', drivePath);

    launchBtn.disabled = true;
    launchBtn.textContent = 'Opening...';

    try {
        const result = await invoke('launch_file', {
            filePath: filePath,
            driveMountPath: drivePath
        });

        if (result.success) {
            showResult(
                `Opened in ${result.app_name}!\n` +
                `File ID: ${result.file_id}\n` +
                `URL: ${result.url}`,
                true
            );
        } else {
            showResult(result.error || 'Unknown error', false);
        }
    } catch (error) {
        showResult(`Error: ${error}`, false);
    } finally {
        launchBtn.disabled = false;
        launchBtn.textContent = 'Open in Google Workspace';
    }
});

function showResult(message, success) {
    resultDiv.textContent = message;
    resultDiv.className = 'result ' + (success ? 'success' : 'error');
}

// Check for accounts on load
async function checkAccounts() {
    try {
        const accounts = await invoke('get_accounts');
        if (accounts.length === 0) {
            showResult('No Google Drive accounts found. Make sure Google Drive for Desktop is installed and syncing.', false);
        } else {
            console.log('Found Google Drive accounts:', accounts);
        }
    } catch (error) {
        console.error('Error checking accounts:', error);
    }
}

// Run on load
checkAccounts();
