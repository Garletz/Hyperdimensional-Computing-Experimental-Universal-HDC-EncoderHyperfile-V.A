import React, { useState, useCallback } from 'react';

interface ReconstructionResult {
  originalFileName: string;
  reconstructedHex: string;
  reconstructedText: string;
  tokensCount: number;
  accuracy: number;
}

interface ReconstructionTabProps {
  onReconstructed?: (result: ReconstructionResult) => void;
}

// Tauri environment detection
const isTauriEnvironment = () => {
  return typeof window !== 'undefined' && (window as any).__TAURI__ !== undefined;
};

// Function to get Tauri API safely
const getTauriInvoke = async () => {
  try {
    // Try direct import first (works in Tauri app)
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke;
  } catch (importError) {
    console.warn('Direct Tauri import failed, trying via window.__TAURI__:', importError);
    
    // Fallback to global API
    if (isTauriEnvironment()) {
      try {
        const tauri = (window as any).__TAURI__;
        return tauri?.invoke || null;
      } catch (globalError) {
        console.warn('Global Tauri access failed:', globalError);
      }
    }
    
    return null;
  }
};

export const ReconstructionTab: React.FC<ReconstructionTabProps> = ({ onReconstructed }) => {
  const [selectedFiles, setSelectedFiles] = useState<FileList | null>(null);
  const [isProcessing, setIsProcessing] = useState(false);
  const [result, setResult] = useState<ReconstructionResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const handleFileSelect = useCallback((event: React.ChangeEvent<HTMLInputElement>) => {
    const files = event.target.files;
    if (files && files.length > 0) {
      setSelectedFiles(files);
      setError(null);
      setResult(null);
      setSuccess(null);
    }
  }, []);

  const handleDrop = useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    const files = event.dataTransfer.files;
    if (files && files.length > 0) {
      setSelectedFiles(files);
      setError(null);
      setResult(null);
      setSuccess(null);
    }
  }, []);

  const handleDragOver = useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
  }, []);

  const processNpyFiles = async () => {
    if (!selectedFiles || selectedFiles.length === 0) {
      setError('Please select .npy files');
      return;
    }

    try {
      setIsProcessing(true);
      setError(null);
      setSuccess(null);

      // Get Tauri invoke function
      const invoke = await getTauriInvoke();
      if (!invoke) {
        throw new Error('This feature requires the Tauri application. Please use the desktop application or verify Tauri is properly configured.');
      }

      // Look for the 3 required files for pure HDC reconstruction
      let contentFile: File | null = null;
      let positionFile: File | null = null;
      let pairsFile: File | null = null;
      let originalFileName = '';
      let tokensCount = 0;

      // Identify the 3 required files
      for (let i = 0; i < selectedFiles.length; i++) {
        const file = selectedFiles[i];
        
        if (file.name.includes('_content.npy')) {
          contentFile = file;
          // Extract original name and token count
          const match = file.name.match(/(.+)_(\d+)_content\.npy$/);
          if (match) {
            originalFileName = match[1];
            tokensCount = parseInt(match[2], 10);
          }
        } else if (file.name.includes('_position.npy')) {
          positionFile = file;
        } else if (file.name.includes('_pairs.npy') && !file.name.includes('individual_pairs')) {
          pairsFile = file;
        }
      }

      // Check that all files are present
      if (!contentFile || !positionFile || !pairsFile) {
        const missing = [];
        if (!contentFile) missing.push('*_content.npy');
        if (!positionFile) missing.push('*_position.npy');
        if (!pairsFile) missing.push('*_pairs.npy');
        throw new Error(`Missing files for pure HDC reconstruction: ${missing.join(', ')}. Please select the 3 files generated during encoding.`);
      }

      console.log(`🔄 Pure HDC reconstruction of file: ${originalFileName} (${tokensCount} tokens)`);

      // Read the 3 .npy files
      const contentBuffer = await contentFile.arrayBuffer();
      const positionBuffer = await positionFile.arrayBuffer();
      const pairsBuffer = await pairsFile.arrayBuffer();
      
      const contentData = new Uint8Array(contentBuffer);
      const positionData = new Uint8Array(positionBuffer);
      const pairsData = new Uint8Array(pairsBuffer);

      console.log('📤 Data sent to Rust for pure HDC reconstruction:');
      console.log('  - contentFile:', contentFile.name, 'size:', contentData.length);
      console.log('  - positionFile:', positionFile.name, 'size:', positionData.length);
      console.log('  - pairsFile:', pairsFile.name, 'size:', pairsData.length);
      console.log('  - tokensCount:', tokensCount);

      // Call Rust function for pure HDC reconstruction
      console.log('🚀 Calling decode_pure_hdc_from_files...');
      const reconstructedTokens = await invoke('decode_pure_hdc_from_files', {
        contentData: Array.from(contentData),
        positionData: Array.from(positionData),
        pairsData: Array.from(pairsData),
        originalTokensCount: tokensCount
      }) as string[];

      console.log('✅ Reconstruction successful:', reconstructedTokens);

      // Reconstruct hex string
      const reconstructedHex = reconstructedTokens.join('');
      
      // Convert hex to text
      let reconstructedText = '';
      try {
        for (let i = 0; i < reconstructedHex.length; i += 2) {
          const hexByte = reconstructedHex.substr(i, 2);
          const byte = parseInt(hexByte, 16);
          if (!isNaN(byte)) {
            reconstructedText += String.fromCharCode(byte);
          }
        }
      } catch (textError) {
        console.warn('Error converting hex to text:', textError);
        reconstructedText = '[Conversion impossible]';
      }

      // Calculate accuracy (approximate)
      const accuracy = reconstructedTokens.filter(token => token !== '??').length / reconstructedTokens.length;

      const reconstructionResult: ReconstructionResult = {
        originalFileName: originalFileName || 'unknown',
        reconstructedHex,
        reconstructedText,
        tokensCount,
        accuracy: accuracy * 100
      };

      setResult(reconstructionResult);
      setSuccess(`Reconstruction successful! Accuracy: ${accuracy * 100}%`);
      
      if (onReconstructed) {
        onReconstructed(reconstructionResult);
      }

    } catch (error) {
      console.error('❌ Error during reconstruction:', error);
      setError(error instanceof Error ? error.message : 'Unknown error during reconstruction');
    } finally {
      setIsProcessing(false);
    }
  };

  return (
    <div className="reconstruction-tab">
      <h2>🔄 HDC Reconstruction</h2>
      <p>Select the .npy files generated during encoding to reconstruct the original file.</p>
      
      {/* Experimental Warning */}
      <div className="status-message status-processing">
        <strong>⚠️ EXPERIMENTAL:</strong> Reconstruction accuracy may be poor for files with repeated patterns. 
        This is a research prototype with known limitations.
      </div>

      {/* File selection zone */}
      <div 
        className={`drop-area ${isProcessing ? 'processing' : ''}`}
        onDrop={handleDrop}
        onDragOver={handleDragOver}
      >
        <div className="drop-content">
          <div className="upload-icon">📁</div>
          <h3>Drag and drop your .npy files here</h3>
          <p>or</p>
          <input
            type="file"
            multiple
            accept=".npy"
            onChange={handleFileSelect}
            style={{ display: 'none' }}
            id="npy-file-input"
          />
          <label htmlFor="npy-file-input" className="file-input-button">
            Select .npy files
          </label>
          <div className="file-types">
            Supported formats: .npy (NumPy arrays)
          </div>
        </div>
      </div>

      {/* Selected files */}
      {selectedFiles && selectedFiles.length > 0 && (
        <div className="selected-files">
          <h4>Selected files:</h4>
          <ul>
            {Array.from(selectedFiles).map((file, index) => (
              <li key={index}>
                {file.name} ({(file.size / 1024).toFixed(2)} KB)
              </li>
            ))}
          </ul>
          <button 
            onClick={processNpyFiles}
            disabled={isProcessing}
            className="file-input-button"
          >
            {isProcessing ? (
              <>
                <span className="spinner"></span>
                Reconstruction in progress...
              </>
            ) : (
              'Start reconstruction'
            )}
          </button>
        </div>
      )}

      {/* Status messages */}
      {error && (
        <div className="status-message status-error">
          <strong>❌ Error:</strong> {error}
        </div>
      )}

      {success && (
        <div className="status-message status-success">
          <strong>✅ Success:</strong> {success}
        </div>
      )}

      {/* Reconstruction result */}
      {result && (
        <div className="reconstruction-result">
          <h3>📋 Reconstruction Result</h3>
          <div className="file-stats">
            <div className="stat-item">
              <div className="stat-value">{result.originalFileName}</div>
              <div className="stat-label">Original file</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{result.tokensCount}</div>
              <div className="stat-label">Tokens</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{result.accuracy.toFixed(1)}%</div>
              <div className="stat-label">Accuracy</div>
            </div>
          </div>
          
          <div className="reconstruction-content">
            <h4>Reconstructed content:</h4>
            <div className="hex-preview">
              <strong>Hex:</strong> {result.reconstructedHex}
            </div>
            <div className="hex-preview">
              <strong>Text:</strong> {result.reconstructedText}
            </div>
          </div>
        </div>
      )}

      {/* Instructions */}
      <div className="instructions">
        <h4>📝 Instructions - Pure HDC Reconstruction:</h4>
        <ol>
          <li>Select the <strong>3 .npy files</strong> generated during encoding</li>
          <li>Required files: <code>*_content.npy</code>, <code>*_position.npy</code>, <code>*_pairs.npy</code></li>
          <li>The filename must contain the token count (e.g., <code>file_timestamp_2_content.npy</code>)</li>
          <li>Authentic HDC reconstruction (unbinding on bundled vector)</li>
          <li>Click "Start reconstruction" to recover the original content</li>
        </ol>
      </div>
    </div>
  );
};
