interface WaveformIconProps {
  loading: boolean;
}

export function WaveformIcon({ loading }: WaveformIconProps) {
  return (
    <span
      className={`waveform-indicator${loading ? " is-loading" : ""}`}
      role={loading ? "status" : undefined}
      aria-label={loading ? "正在润色" : undefined}
      aria-hidden={loading ? undefined : true}
      data-loading={loading ? "true" : "false"}
    >
      <span className="waveform-bar bar-1" />
      <span className="waveform-bar bar-2" />
      <span className="waveform-bar bar-3" />
      <span className="waveform-bar bar-4" />
      <span className="waveform-bar bar-5" />
    </span>
  );
}
