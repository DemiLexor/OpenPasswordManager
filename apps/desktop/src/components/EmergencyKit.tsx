import { createPortal } from 'react-dom';
import { useI18n } from '../i18n';

/** Printable Emergency Kit; only visible in the print stylesheet. */
export function EmergencyKit({ secretKey }: { secretKey: string }) {
  const { t } = useI18n();
  return createPortal(
    <div className="print-only">
      <h1>OpenPassword — {t.emergencyKit}</h1>
      <p style={{ marginTop: 12 }}>{t.kitWarning}</p>
      <h3 style={{ marginTop: 24 }}>{t.secretKey}</h3>
      <div className="kit-key">{secretKey}</div>
      <h3 style={{ marginTop: 24 }}>{t.kitPasswordLine}</h3>
      <div className="kit-line" />
      <p style={{ marginTop: 32, fontSize: 12 }}>{new Date().toLocaleDateString()}</p>
    </div>,
    document.body,
  );
}
