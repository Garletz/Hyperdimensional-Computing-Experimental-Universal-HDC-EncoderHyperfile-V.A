import React, { useState } from 'react';
import './TitleBarOverlay.css';

interface MenuItemProps {
  label: string;
  items: Array<{
    label: string;
    shortcut?: string;
    action: () => void;
    separator?: boolean;
  }>;
}

const MenuDropdown: React.FC<MenuItemProps> = ({ label, items }) => {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <div className="overlay-menu-item" onMouseEnter={() => setIsOpen(true)} onMouseLeave={() => setIsOpen(false)}>
      <button className="overlay-menu-button">
        {label}
      </button>
      {isOpen && (
        <div className="overlay-menu-dropdown">
          {items.map((item, index) => (
            item.separator ? (
              <div key={index} className="overlay-menu-separator" />
            ) : (
              <div
                key={index}
                className="overlay-menu-dropdown-item"
                onClick={() => {
                  item.action();
                  setIsOpen(false);
                }}
              >
                <span>{item.label}</span>
                {item.shortcut && <span className="overlay-menu-shortcut">{item.shortcut}</span>}
              </div>
            )
          ))}
        </div>
      )}
    </div>
  );
};

export const TitleBarOverlay: React.FC = () => {
  const fileMenuItems = [
    { label: 'New', shortcut: 'Ctrl+N', action: () => console.log('New file') },
    { label: 'Open...', shortcut: 'Ctrl+O', action: () => console.log('Open file') },
    { separator: true, label: '', action: () => {} },
    { label: 'Save', shortcut: 'Ctrl+S', action: () => console.log('Save file') },
    { label: 'Save As...', shortcut: 'Ctrl+Shift+S', action: () => console.log('Save as') },
    { separator: true, label: '', action: () => {} },
    { label: 'Process File', shortcut: 'Ctrl+P', action: () => console.log('Process file') },
    { separator: true, label: '', action: () => {} },
    { label: 'Quit', shortcut: 'Ctrl+Q', action: () => console.log('Quit') },
  ];

  const editMenuItems = [
    { label: 'Undo', shortcut: 'Ctrl+Z', action: () => console.log('Undo') },
    { label: 'Redo', shortcut: 'Ctrl+Y', action: () => console.log('Redo') },
    { separator: true, label: '', action: () => {} },
    { label: 'Cut', shortcut: 'Ctrl+X', action: () => console.log('Cut') },
    { label: 'Copy', shortcut: 'Ctrl+C', action: () => console.log('Copy') },
    { label: 'Paste', shortcut: 'Ctrl+V', action: () => console.log('Paste') },
    { separator: true, label: '', action: () => {} },
    { label: 'Select All', shortcut: 'Ctrl+A', action: () => console.log('Select all') },
  ];

  const selectionMenuItems = [
    { label: 'Select Hex Data', action: () => console.log('Select hex') },
    { label: 'Select HDC Vectors', action: () => console.log('Select vectors') },
    { label: 'Clear Selection', shortcut: 'Escape', action: () => console.log('Clear selection') },
  ];

  const viewMenuItems = [
    { label: 'Toggle Developer Tools', shortcut: 'F12', action: () => console.log('Toggle devtools') },
    { label: 'Reload', shortcut: 'Ctrl+R', action: () => console.log('Reload') },
    { separator: true, label: '', action: () => {} },
    { label: 'Zoom In', shortcut: 'Ctrl++', action: () => console.log('Zoom in') },
    { label: 'Zoom Out', shortcut: 'Ctrl+-', action: () => console.log('Zoom out') },
    { label: 'Reset Zoom', shortcut: 'Ctrl+0', action: () => console.log('Reset zoom') },
    { separator: true, label: '', action: () => {} },
    { label: 'Full Screen', shortcut: 'F11', action: () => console.log('Fullscreen') },
  ];

  const toolsMenuItems = [
    { label: 'HDC Encoder', action: () => console.log('HDC Encoder') },
    { label: 'File Converter', action: () => console.log('File Converter') },
    { label: 'Numpy Storage', action: () => console.log('Numpy Storage') },
    { separator: true, label: '', action: () => {} },
    { label: 'Validate Hex', action: () => console.log('Validate hex') },
    { label: 'Get Statistics', action: () => console.log('Get stats') },
  ];

  const helpMenuItems = [
    { label: 'About HDC Universal File Encoder', action: () => console.log('About') },
    { label: 'Documentation', action: () => console.log('Documentation') },
    { label: 'Keyboard Shortcuts', shortcut: 'Ctrl+/', action: () => console.log('Shortcuts') },
  ];

  return (
    <div className="title-bar-overlay">
      <div className="overlay-app-info">
        <span className="overlay-app-icon">🧠</span>
        <span className="overlay-app-title">Hyperfile V.A</span>
      </div>
      <div className="overlay-menu-bar" data-tauri-drag-region>
        <MenuDropdown label="File" items={fileMenuItems} />
        <MenuDropdown label="Edit" items={editMenuItems} />
        <MenuDropdown label="Selection" items={selectionMenuItems} />
        <MenuDropdown label="View" items={viewMenuItems} />
        <MenuDropdown label="Tools" items={toolsMenuItems} />
        <MenuDropdown label="Help" items={helpMenuItems} />
      </div>
    </div>
  );
};
