import React, { useCallback, useState, useRef } from 'react';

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

interface FileDropZoneProps {
  onFileProcessed: (result: any) => void;
  onProcessing: (isProcessing: boolean) => void;
}

export const FileDropZone: React.FC<FileDropZoneProps> = ({ onFileProcessed, onProcessing }) => {
  const [isDragOver, setIsDragOver] = useState(false);
  const [isProcessing, setIsProcessing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(true);
  }, []);

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(false);
  }, []);

  const processFile = async (file: File) => {
    try {
      // Reset states
      setError(null);
      setSuccess(null);
      setIsProcessing(true);
      onProcessing(true);
      
      // File validation
      if (file.size > 100 * 1024 * 1024) { // 100MB max
        throw new Error('File too large (max 100MB)');
      }
      
      // Get Tauri invoke function
      const invoke = await getTauriInvoke();
      if (!invoke) {
        throw new Error('This feature requires the Tauri application. Please use the desktop application or verify Tauri is properly configured.');
      }
      
      // Convert file to ArrayBuffer to send to Rust
      const arrayBuffer = await file.arrayBuffer();
      const uint8Array = new Uint8Array(arrayBuffer);
      
      console.log(`🔄 Processing file: ${file.name} (${file.size} bytes)`);
      
      // Debug log of sent data
      console.log('📤 Data sent to Rust:');
      console.log('  - fileName:', file.name);
      console.log('  - fileData length:', uint8Array.length);
      console.log('  - fileData preview:', Array.from(uint8Array.slice(0, 10)));
      
      // Call Rust function to process file
      console.log('🚀 Calling process_file...');
      const result = await invoke('process_file', {
        fileName: file.name,
        fileData: Array.from(uint8Array)
      });
      
      console.log('✅ Processing successful:', result);
      console.log('🔍 DEBUG - Raw result from Rust:');
      console.log('  - Type:', typeof result);
      console.log('  - Keys:', result ? Object.keys(result) : 'null/undefined');
      console.log('  - JSON:', JSON.stringify(result, null, 2));
      
      setSuccess(`File ${file.name} processed successfully!`);
      
      console.log('📨 Sending result to parent component...');
      onFileProcessed(result);
      
    } catch (error) {
      console.error('❌ Error processing file:', error);
      const errorMessage = error instanceof Error ? error.message : 'Unknown error during processing';
      setError(errorMessage);
      
      // Don't crash the app, just display the error
    } finally {
      setIsProcessing(false);
      onProcessing(false);
    }
  };

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragOver(false);
    
    const files = Array.from(e.dataTransfer.files);
    if (files.length > 0) {
      processFile(files[0]);
    }
  }, [onFileProcessed, onProcessing]);

  const handleFileSelect = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files;
    if (files && files.length > 0) {
      processFile(files[0]);
    }
  }, [onFileProcessed, onProcessing]);

  const handleClick = () => {
    fileInputRef.current?.click();
  };

  return (
    <div className="file-drop-zone">
      <div
        className={`drop-area ${isDragOver ? 'drag-over' : ''} ${isProcessing ? 'processing' : ''}`}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        onClick={handleClick}
      >
        <input
          ref={fileInputRef}
          type="file"
          onChange={handleFileSelect}
          style={{ display: 'none' }}
          accept="*/*"
        />
        
        <div className="drop-content">
          {isProcessing ? (
            <div className="processing-content">
              <div className="spinner"></div>
              <p>Processing in progress...</p>
              <p className="processing-details">HDC encoding in progress</p>
            </div>
          ) : error ? (
            <div className="error-content">
              <div className="error-icon">⚠️</div>
              <h3>Processing Error</h3>
              <p className="error-message">{error}</p>
              <button 
                className="retry-button" 
                onClick={(e) => { e.stopPropagation(); setError(null); }}
              >
                Try Again
              </button>
            </div>
          ) : success ? (
            <div className="success-content">
              <div className="success-icon">✅</div>
              <h3>Processing Successful!</h3>
              <p className="success-message">{success}</p>
              <button 
                className="new-file-button" 
                onClick={(e) => { e.stopPropagation(); setSuccess(null); }}
              >
                Process Another File
              </button>
            </div>
          ) : (
            <>
              <div className="upload-icon">
                <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
                  <polyline points="7,10 12,15 17,10"/>
                  <line x1="12" y1="15" x2="12" y2="3"/>
                </svg>
              </div>
              <h3>Drop your file here</h3>
              <p>or click to select a file</p>
              <p className="file-types">All file types supported (max 100MB)</p>
              <div className="experimental-note">
                <strong>⚠️ EXPERIMENTAL:</strong> This is a research prototype. 
                Files with repeated patterns may fail to reconstruct properly.
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
};

