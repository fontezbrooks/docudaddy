import { useState } from "react";
import { Button } from "@/components/ui/button";

interface GuidePreviewProps {
  content: string;
  onExport: (filepath: string) => Promise<void>;
  onClose: () => void;
}

export function GuidePreview({
  content,
  onExport,
  onClose,
}: GuidePreviewProps) {
  const [isExporting, setIsExporting] = useState(false);
  const [exportPath, setExportPath] = useState("");
  const [showExportDialog, setShowExportDialog] = useState(false);
  const [copySuccess, setCopySuccess] = useState(false);

  const handleExport = async () => {
    if (!exportPath.trim()) return;

    setIsExporting(true);
    try {
      await onExport(exportPath.trim());
      setShowExportDialog(false);
      setExportPath("");
    } finally {
      setIsExporting(false);
    }
  };

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(content);
      setCopySuccess(true);
      setTimeout(() => setCopySuccess(false), 2000);
    } catch (err) {
      console.error("Failed to copy:", err);
    }
  };

  return (
    <div className="guide-preview">
      <div className="preview-header">
        <h2>
          <span className="header-icon">📄</span>
          Generated Guide
        </h2>
        <div className="header-actions">
          <Button className="btn-secondary" onClick={handleCopy}>
            {copySuccess ? "✅ Copied!" : "📋 Copy"}
          </Button>
          <Button
            className="btn-primary"
            onClick={() => setShowExportDialog(true)}
          >
            💾 Export
          </Button>
          <Button className="btn-close" onClick={onClose}>
            ✕
          </Button>
        </div>
      </div>

      {showExportDialog && (
        <div className="export-dialog">
          <h4>Export Guide</h4>
          <input
            type="text"
            value={exportPath}
            onChange={(e) => setExportPath(e.target.value)}
            placeholder="Enter file path (e.g., ~/Documents/guide.md)"
            disabled={isExporting}
          />
          <div className="dialog-actions">
            <Button
              className="btn-secondary"
              onClick={() => setShowExportDialog(false)}
              disabled={isExporting}
            >
              Cancel
            </Button>
            <Button
              className="btn-primary"
              onClick={handleExport}
              disabled={!exportPath.trim() || isExporting}
            >
              {isExporting ? "Exporting..." : "Save"}
            </Button>
          </div>
        </div>
      )}

      <div className="preview-content">
        <pre className="markdown-preview">
          <code>{content}</code>
        </pre>
      </div>

      <div className="preview-footer">
        <p className="hint">
          💡 Tip: Copy the markdown and paste into any markdown editor for
          formatted preview
        </p>
      </div>
    </div>
  );
}
