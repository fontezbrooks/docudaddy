import { useState, useEffect, useRef } from "react";
import "./GuideNameModal.css";

interface GuideNameModalProps {
  isOpen: boolean;
  onSubmit: (title: string) => void;
  onCancel: () => void;
}

export function GuideNameModal({ isOpen, onSubmit, onCancel }: GuideNameModalProps) {
  const [title, setTitle] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isOpen && inputRef.current) {
      inputRef.current.focus();
      setTitle(""); // Reset on open
    }
  }, [isOpen]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (title.trim()) {
      onSubmit(title.trim());
      setTitle("");
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") {
      onCancel();
    }
  };

  if (!isOpen) return null;

  return (
    <div className="modal-overlay" onClick={onCancel}>
      <div className="modal-content" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Name Your Guide</h3>
        </div>

        <form onSubmit={handleSubmit}>
          <div className="modal-body">
            <input
              ref={inputRef}
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder="e.g., How to Setup Email"
              className="guide-name-input"
              maxLength={100}
            />
          </div>

          <div className="modal-footer">
            <button
              type="button"
              onClick={onCancel}
              className="btn-cancel"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={!title.trim()}
              className="btn-start"
            >
              Start Recording
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
