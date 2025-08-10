import React from 'react';
import { createRoot } from 'react-dom/client';
import { FileDropZone } from './components/FileDropZone';
import { HexViewer } from './components/HexViewer';
import { ProgressTracker } from './components/ProgressTracker';
import { FileDownloader } from './components/FileDownloader';
import { ReconstructionTab } from './components/ReconstructionTab';
import { TitleBarOverlay } from './components/TitleBarOverlay';

import "./styles/app.css";

interface ProcessingResult {
  file_name: string;        // Corresponds to Rust backend
  file_size: number;
  hex_data: string;         // Corresponds to Rust backend
  hdc_vectors: {
    content: number[];
    position: number[];
    pairs: number[];
  };
  stats: {
    original_bytes: number;   // Corresponds to Rust backend
    hex_tokens: number;
    unique_tokens: number;
    processing_time_ms: number;
    storage_size_mb: number;
  };
  saved_files: string[];     // Corresponds to Rust backend
}

interface ReconstructionResult {
  originalFileName: string;
  reconstructedHex: string;
  reconstructedText: string;
  tokensCount: number;
  accuracy: number;
}

// Tauri environment detection
const isTauriEnvironment = () => {
  return typeof window !== 'undefined' && (window as any).__TAURI__ !== undefined;
};

const App: React.FC = () => {
  const [activeTab, setActiveTab] = React.useState<'encode' | 'decode'>('encode');
  const [isProcessing, setIsProcessing] = React.useState(false);
  const [result, setResult] = React.useState<ProcessingResult | null>(null);
  const [reconstructionResult, setReconstructionResult] = React.useState<ReconstructionResult | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [showSuccess, setShowSuccess] = React.useState(false);
  const [isTauri] = React.useState(isTauriEnvironment());
  const [progressSteps, setProgressSteps] = React.useState<Array<{name: string, status: 'pending' | 'completed' | 'error'}>>([
    { name: 'Reading file', status: 'pending' },
    { name: 'Hexadecimal conversion', status: 'pending' },
    { name: 'HDC tokenization', status: 'pending' },
    { name: 'HDC encoding', status: 'pending' },
    { name: 'Generating .npy files', status: 'pending' },
    { name: 'Saving files', status: 'pending' }
  ]);
  const [currentStep, setCurrentStep] = React.useState(0);

  // No menu event handlers needed - using TitleBarOverlay component

  const handleFileProcessed = (processedResult: ProcessingResult) => {
    console.log('📋 Processing result received:', processedResult);
    
    // Debug log for troubleshooting
    console.log('🔍 DEBUG - Result structure:');
    console.log('  - file_name:', processedResult?.file_name);
    console.log('  - file_size:', processedResult?.file_size);
    console.log('  - hex_data:', processedResult?.hex_data?.length, 'characters');
    console.log('  - stats:', processedResult?.stats);
    console.log('  - stats.hex_tokens:', processedResult?.stats?.hex_tokens);
    console.log('  - stats.processing_time_ms:', processedResult?.stats?.processing_time_ms);
    console.log('  - stats.storage_size_mb:', processedResult?.stats?.storage_size_mb);
    console.log('  - saved_files:', processedResult?.saved_files);
    
    // Validate result structure before using it
    if (!processedResult || !processedResult.stats) {
      console.error('❌ Invalid result - missing structure:', processedResult);
      setError('Invalid processing result - missing data structure');
      return;
    }
    
    // Add default values to avoid crashes
    const safeResult = {
      ...processedResult,
      stats: {
        ...processedResult.stats,
        hex_tokens: processedResult.stats.hex_tokens || 0,
        processing_time_ms: processedResult.stats.processing_time_ms || 0,
        storage_size_mb: processedResult.stats.storage_size_mb || 0,
        original_bytes: processedResult.stats.original_bytes || 0,
        unique_tokens: processedResult.stats.unique_tokens || 0
      },
      saved_files: processedResult.saved_files || []
    };
    
    console.log('✅ Safe result:', safeResult);
    setResult(safeResult);
    setError(null);
    setShowSuccess(true);
    
    // Auto-hide success message after 5 seconds
    setTimeout(() => setShowSuccess(false), 5000);
    
    // Simulate step progression for better UX
    const steps: ('pending' | 'completed')[] = ['pending', 'completed', 'completed', 'completed', 'completed'];
    steps.forEach((status, index) => {
      setTimeout(() => {
        setCurrentStep(index + 1);
        setProgressSteps(prev => prev.map((step, i) => 
          i <= index ? { ...step, status } : step
        ));
      }, index * 200); // 200ms between each step
    });
  };

  const handleProcessing = (processing: boolean) => {
    console.log('🔄 Processing state:', processing);
    setIsProcessing(processing);
    if (processing) {
      setError(null);
      if (activeTab === 'encode') {
        setResult(null);
      } else {
        setReconstructionResult(null);
      }
    }
  };

  // Reconstruction function
  const handleReconstructed = (reconstructedResult: ReconstructionResult) => {
    console.log('🔄 Reconstruction result received:', reconstructedResult);
    setReconstructionResult(reconstructedResult);
    setError(null);
    setShowSuccess(true);
    setTimeout(() => setShowSuccess(false), 5000);
  };

  const resetApp = () => {
    setResult(null);
    setReconstructionResult(null);
    setError(null);
    setIsProcessing(false);
    setCurrentStep(0);
    setShowSuccess(false);
    setProgressSteps(prev => prev.map(step => ({ ...step, status: 'pending' })));
  };

  const switchTab = (tab: 'encode' | 'decode') => {
    setActiveTab(tab);
    resetApp();
  };



  return (
    <div className="app-container">
      <TitleBarOverlay />
      <header className="app-header">
        <h1 className="app-title">🔬 Hyperfile V.A - Experimental HDC Encoder</h1>
        <p className="app-subtitle">Convert any file to high-dimensional HDC vectors (RESEARCH PROTOTYPE)</p>
        
        {/* Experimental Warning */}
        <div className="status-message status-processing">
          <strong>⚠️ EXPERIMENTAL WARNING:</strong> This is a research prototype. Current implementation has significant limitations including repetition failures and no real compression. Use for research purposes only.
        </div>
        
        {/* Navigation Tabs */}
        <div className="tab-navigation">
          <button 
            className={`tab-button ${activeTab === 'encode' ? 'active' : ''}`}
            onClick={() => switchTab('encode')}
          >
            📤 Encoding
          </button>
          <button 
            className={`tab-button ${activeTab === 'decode' ? 'active' : ''}`}
            onClick={() => switchTab('decode')}
          >
            📥 Reconstruction
          </button>
        </div>
        
        {/* Stats Display */}
        {result && activeTab === 'encode' && (
          <div className="file-stats">
            <div className="stat-item">
              <div className="stat-value">📁</div>
              <div className="stat-label">{result.file_name}</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{result.stats.hex_tokens}</div>
              <div className="stat-label">Tokens</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{result.stats.processing_time_ms}ms</div>
              <div className="stat-label">Time</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{result.stats.storage_size_mb.toFixed(2)}MB</div>
              <div className="stat-label">Size</div>
            </div>
          </div>
        )}
        
        {reconstructionResult && activeTab === 'decode' && (
          <div className="file-stats">
            <div className="stat-item">
              <div className="stat-value">📁</div>
              <div className="stat-label">{reconstructionResult.originalFileName}</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{reconstructionResult.tokensCount}</div>
              <div className="stat-label">Decoded tokens</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{reconstructionResult.reconstructedText.length}</div>
              <div className="stat-label">Characters</div>
            </div>
            <div className="stat-item">
              <div className="stat-value">{reconstructionResult.accuracy.toFixed(1)}%</div>
              <div className="stat-label">Accuracy</div>
            </div>
          </div>
        )}
        
        {/* Success Message */}
        {showSuccess && (
          <div className="status-message status-success slide-in">
            ✅ {activeTab === 'encode' ? 'Encoding' : 'Reconstruction'} completed successfully!
          </div>
        )}
        
        {/* Environment Warning */}
        {!isTauri && (
          <div className="status-message status-processing">
            <strong>ℹ️ Browser Mode:</strong> You are using the web interface. For full HDC encoding, please use the Tauri desktop application.
          </div>
        )}
      </header>

      <main className="main-content">
        {activeTab === 'encode' ? (
          <div className="content-card">
            <FileDropZone 
              onFileProcessed={handleFileProcessed}
              onProcessing={handleProcessing}
            />
          </div>
        ) : (
          <div className="content-card">
            <ReconstructionTab onReconstructed={handleReconstructed} />
          </div>
        )}
        
        <div className="content-card">
          <ProgressTracker 
            steps={progressSteps}
            currentStep={currentStep}
            show={isProcessing || result !== null || reconstructionResult !== null || error !== null}
          />
          
          {error && (
            <div className="status-message status-error">
              <strong>❌ Processing Error:</strong> {error}
              <br />
              <button onClick={resetApp} className="file-input-button mt-4">
                Try Again
              </button>
            </div>
          )}
          
          {result && activeTab === 'encode' && (
            <>
              <FileDownloader 
                savedFiles={result.saved_files}
                show={true}
              />
              <HexViewer 
                hexData={result.hex_data}
                fileName={result.file_name}
                show={true}
              />
            </>
          )}
          
          {reconstructionResult && activeTab === 'decode' && (
            <div className="reconstruction-result">
              <h3>🎯 Reconstructed File</h3>
              <div className="hex-viewer">
                <div className="hex-line">
                  <span className="hex-offset">Reconstructed hex:</span>
                  <span className="hex-bytes">{reconstructionResult.reconstructedHex.slice(0, 100)}...</span>
                </div>
              </div>
              <button className="file-input-button mt-4">
                💾 Download reconstructed file
              </button>
            </div>
          )}
        </div>
      </main>

      <footer className="app-footer">
        <div className="footer-content">
          <p>🚀 HYPERFILE V.A EXPERIMENTAL v1.0</p>
          <p className="footer-tech">Rust + Tauri + React | HDC 10k-dim | NumPy compatible | RESEARCH PROTOTYPE</p>
        </div>
      </footer>
    </div>
  );
};

// Render React application
const root = createRoot(document.getElementById('root') as HTMLElement);
root.render(<App />);
