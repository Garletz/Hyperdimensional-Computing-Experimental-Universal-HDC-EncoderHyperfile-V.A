import React from 'react';

interface ProgressStep {
  name: string;
  status: 'pending' | 'processing' | 'completed' | 'error';
  message?: string;
}

interface ProgressTrackerProps {
  steps: ProgressStep[];
  currentStep: number;
  show: boolean;
}

export const ProgressTracker: React.FC<ProgressTrackerProps> = ({ steps, currentStep, show }) => {
  if (!show) return null;

  const getStepIcon = (status: ProgressStep['status']) => {
    switch (status) {
      case 'completed':
        return '✓';
      case 'processing':
        return '⟳';
      case 'error':
        return '✗';
      default:
        return '○';
    }
  };

  const getStepClass = (status: ProgressStep['status']) => {
    switch (status) {
      case 'completed':
        return 'step-completed';
      case 'processing':
        return 'step-processing';
      case 'error':
        return 'step-error';
      default:
        return 'step-pending';
    }
  };

  return (
    <div className="progress-tracker">
      <h3>Processing Progress</h3>
      
      <div className="progress-steps">
        {steps.map((step, index) => (
          <div key={index} className={`progress-step ${getStepClass(step.status)}`}>
            <div className="step-icon">
              {getStepIcon(step.status)}
            </div>
            <div className="step-content">
              <div className="step-name">{step.name}</div>
              {step.message && (
                <div className="step-message">{step.message}</div>
              )}
            </div>
            {index < steps.length - 1 && (
              <div className={`step-connector ${index < currentStep ? 'completed' : ''}`}></div>
            )}
          </div>
        ))}
      </div>
      
      <div className="progress-bar">
        <div 
          className="progress-fill" 
          style={{ width: `${(currentStep / steps.length) * 100}%` }}
        ></div>
      </div>
      
      <div className="progress-text">
        Step {currentStep + 1} of {steps.length}
      </div>
    </div>
  );
};

