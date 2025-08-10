import React from 'react';

interface FileDownloaderProps {
  savedFiles: string[];
  show: boolean;
}

export const FileDownloader: React.FC<FileDownloaderProps> = ({ savedFiles, show }) => {
  if (!show || savedFiles.length === 0) return null;

  const handleDownload = (filename: string) => {
    // For now, just display the filename
    // In a real implementation, we would use Tauri to download
    console.log(`Downloading: ${filename}`);
    alert(`File ${filename} ready for download`);
  };

  const getFileSize = () => {
    // Simulate file size (30KB per vector)
    return "30.0 KB";
  };

  return (
    <div className="file-downloader">
      <div className="downloader-header">
        <h3>📁 GENERATED .NPY FILES</h3>
        <span className="file-count">{savedFiles.length} files created</span>
      </div>
      
      <div className="files-list">
        {savedFiles.map((filename, index) => (
          <div key={index} className="file-item">
            <div className="file-info">
              <div className="file-icon">
                <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                  <polyline points="14,2 14,8 20,8"/>
                  <line x1="16" y1="13" x2="8" y2="13"/>
                  <line x1="16" y1="17" x2="8" y2="17"/>
                  <polyline points="10,9 9,9 8,9"/>
                </svg>
              </div>
              <div className="file-details">
                <div className="file-name">{filename}</div>
                <div className="file-size">{getFileSize()}</div>
              </div>
            </div>
            <button 
              className="download-btn"
              onClick={() => handleDownload(filename)}
            >
              DOWNLOAD
            </button>
          </div>
        ))}
      </div>
      
      <div className="download-info">
        <p>📊 Format: NumPy (.npy)</p>
        <p>🔬 HDC 10,000-dimensional vectors</p>
        <p>💾 Compatible with Python/NumPy</p>
        <p>⚠️ EXPERIMENTAL: These files are for research purposes only</p>
      </div>
    </div>
  );
};




