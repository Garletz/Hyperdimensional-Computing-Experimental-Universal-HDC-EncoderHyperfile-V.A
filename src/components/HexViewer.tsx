import React from 'react';

interface HexViewerProps {
  hexData: string;
  fileName: string;
  show: boolean;
}

export const HexViewer: React.FC<HexViewerProps> = ({ hexData, fileName, show }) => {
  if (!show || !hexData) return null;

  // Format hex data for display
  const formatHex = (hex: string) => {
    const chunks = [];
    for (let i = 0; i < hex.length; i += 32) {
      chunks.push(hex.slice(i, i + 32));
    }
    return chunks;
  };

  const hexChunks = formatHex(hexData);

  return (
    <div className="hex-viewer">
      <div className="hex-header">
        <h3>Hexadecimal Visualization</h3>
        <span className="file-name">{fileName}</span>
        <span className="data-size">{hexData.length} hex characters</span>
      </div>
      
      <div className="hex-content">
        <div className="hex-grid">
          {hexChunks.map((chunk, index) => (
            <div key={index} className="hex-line">
              <span className="line-number">{index.toString().padStart(4, '0')}</span>
              <span className="hex-data">{chunk}</span>
              <span className="ascii-preview">
                {chunk.split('').map((char) => {
                  const ascii = parseInt(char, 16);
                  return ascii >= 32 && ascii <= 126 ? String.fromCharCode(ascii) : '.';
                }).join('')}
              </span>
            </div>
          ))}
        </div>
      </div>
      
      <div className="hex-stats">
        <div className="stat">
          <span className="stat-label">Original size:</span>
          <span className="stat-value">{Math.ceil(hexData.length / 2)} bytes</span>
        </div>
        <div className="stat">
          <span className="stat-label">Hex tokens:</span>
          <span className="stat-value">{hexData.length / 2}</span>
        </div>
        <div className="stat">
          <span className="stat-label">Lines:</span>
          <span className="stat-value">{hexChunks.length}</span>
        </div>
      </div>
    </div>
  );
};

