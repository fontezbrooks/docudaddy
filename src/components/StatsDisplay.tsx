import type { SessionStats } from '../types';

interface StatsDisplayProps {
  stats: SessionStats;
}

function formatTime(ms: number): string {
  const totalSeconds = Math.floor(ms / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  if (hours > 0) {
    return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
  }
  return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
}

export function StatsDisplay({ stats }: StatsDisplayProps) {
  return (
    <div className="stats-display">
      <div className="stat-item timer">
        <span className="stat-icon">⏱️</span>
        <span className="stat-value">{formatTime(stats.elapsed_time_ms)}</span>
        <span className="stat-label">Duration</span>
      </div>

      <div className="stat-item">
        <span className="stat-icon">🖱️</span>
        <span className="stat-value">{stats.click_count}</span>
        <span className="stat-label">Clicks</span>
      </div>

      <div className="stat-item">
        <span className="stat-icon">📸</span>
        <span className="stat-value">{stats.screenshot_count}</span>
        <span className="stat-label">Screenshots</span>
      </div>

      <div className="stat-item">
        <span className="stat-icon">💬</span>
        <span className="stat-value">{stats.word_count}</span>
        <span className="stat-label">Words</span>
      </div>

      <div className="stat-item status">
        <span className={`status-indicator ${stats.is_transcribing ? 'active' : 'inactive'}`}>
          {stats.is_transcribing ? '🎙️ Listening...' : '🔇 Microphone Off'}
        </span>
      </div>
    </div>
  );
}
