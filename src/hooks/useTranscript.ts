import { useState, useCallback, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { TranscriptSegment } from '../types';

interface UseTranscriptState {
  transcript: TranscriptSegment[];
  transcriptText: string;
  wordCount: number;
  isTranscribing: boolean;
  error: string | null;
}

export function useTranscript(isRecording: boolean) {
  const [state, setState] = useState<UseTranscriptState>({
    transcript: [],
    transcriptText: '',
    wordCount: 0,
    isTranscribing: false,
    error: null,
  });

  const pollIntervalRef = useRef<number | null>(null);

  // Poll for transcript updates while recording
  useEffect(() => {
    if (isRecording) {
      pollIntervalRef.current = window.setInterval(async () => {
        try {
          const [transcript, text, wordCount, isActive] = await Promise.all([
            invoke<TranscriptSegment[]>('transcription_get_transcript'),
            invoke<string>('transcription_get_text'),
            invoke<number>('transcription_get_word_count'),
            invoke<boolean>('transcription_is_active'),
          ]);

          setState(s => ({
            ...s,
            transcript,
            transcriptText: text,
            wordCount,
            isTranscribing: isActive,
          }));
        } catch (err) {
          console.error('Failed to get transcript:', err);
        }
      }, 1000);
    } else {
      if (pollIntervalRef.current) {
        clearInterval(pollIntervalRef.current);
        pollIntervalRef.current = null;
      }
    }

    return () => {
      if (pollIntervalRef.current) {
        clearInterval(pollIntervalRef.current);
      }
    };
  }, [isRecording]);

  const getTranscript = useCallback(async () => {
    try {
      const transcript = await invoke<TranscriptSegment[]>('transcription_get_transcript');
      const text = await invoke<string>('transcription_get_text');
      const wordCount = await invoke<number>('transcription_get_word_count');

      setState(s => ({
        ...s,
        transcript,
        transcriptText: text,
        wordCount,
      }));

      return transcript;
    } catch (error) {
      const errorMessage = String(error);
      setState(s => ({ ...s, error: errorMessage }));
      throw error;
    }
  }, []);

  const clearError = useCallback(() => {
    setState(s => ({ ...s, error: null }));
  }, []);

  return {
    ...state,
    getTranscript,
    clearError,
  };
}
