// Tauri イベント購読・初期データ取得・デバウンス自動保存をまとめたフック

import { useCallback, useEffect, useRef, useState } from 'react';
import type { NoticeMessage } from '../components/ToastBanner';
import { toFriendlyError } from '../lib/friendlyError';
import {
  getConfig,
  getEngineStatus,
  getStartupNotice,
  onActionError,
  onConfigUpdated,
  onDeviceActivity,
  onDeviceConnectionChanged,
  onDeviceDetected,
  onEngineStatusChanged,
  onKeyDebug,
  onKeyState,
  onLayerChanged,
  onProfileAutoSwitched,
  saveConfig,
} from '../lib/tauriApi';
import {
  INITIAL_ENGINE_STATUS,
  isLockedSharedKey,
  type AppConfig,
  type DeviceActivityEvent,
  type EngineStatus,
  type KeyDebugEvent,
  type KeyStateEvent,
} from '../types/config';

interface UseAppEngineOptions {
  onDeviceDetectedCloseModal: () => void;
}

export function useAppEngine({ onDeviceDetectedCloseModal }: UseAppEngineOptions) {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [status, setStatus] = useState<EngineStatus>(INITIAL_ENGINE_STATUS);
  const [baseLayer, setBaseLayer] = useState(0);
  const [activeLayer, setActiveLayerState] = useState(0);
  const [selectedKeyId, setSelectedKeyId] = useState('7');
  const [liveEvent, setLiveEvent] = useState<KeyStateEvent | null>(null);
  const [lastActivity, setLastActivity] = useState<DeviceActivityEvent | null>(null);
  const [lastDebugEvent, setLastDebugEvent] = useState<KeyDebugEvent | null>(null);
  const [notice, setNotice] = useState<NoticeMessage | null>(null);
  const [saving, setSaving] = useState(false);

  const saveTimerRef = useRef<number | null>(null);
  const onDetectedCloseRef = useRef(onDeviceDetectedCloseModal);
  onDetectedCloseRef.current = onDeviceDetectedCloseModal;

  // イベント購読を先に確立してから初期データを取得（起動直後の状態・レイヤー通知取りこぼしを防止）
  useEffect(() => {
    let mounted = true;
    const unlisteners: Array<() => void> = [];

    (async () => {
      const listeners = await Promise.all([
        onConfigUpdated((nextCfg) => {
          // デバウンス保存待ち中はミニ画面設定のみマージし、編集中の入力巻き戻りを防止
          if (saveTimerRef.current === null) {
            setConfig(nextCfg);
          } else {
            setConfig((prev) =>
              prev
                ? {
                    ...prev,
                    showMiniOverlay: nextCfg.showMiniOverlay,
                    miniOverlayExpanded: nextCfg.miniOverlayExpanded,
                  }
                : nextCfg,
            );
          }
        }),
        onKeyState((ev) => {
          setLiveEvent(ev);
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
          // テンキー側で押したキーをUI側でも自動選択する（無効化されたnum・共有固定キー・解放時は無視）
          if (
            (ev.phase === 'holding' || ev.phase === 'tap') &&
            ev.keyId !== 'num' &&
            !isLockedSharedKey(ev.keyId)
          ) {
            setSelectedKeyId(ev.keyId);
          }
        }),
        onEngineStatusChanged((st) => {
          setActiveLayerState(st.activeLayer);
          setBaseLayer(st.baseLayer);
          setStatus((prev) => {
            if (!prev.paused && st.paused) {
              setNotice({
                tone: 'warn',
                text: '一時停止しました。テンキーの入力は通常通り素通しされます。',
              });
            }
            return st;
          });
        }),
        onDeviceDetected((dev) => {
          setConfig((prev) =>
            prev
              ? {
                  ...prev,
                  selectedDevicePath: dev.devicePath,
                  selectedDeviceName: dev.displayName,
                }
              : prev,
          );
          setNotice({
            tone: 'success',
            text: `「${dev.displayName}」を登録しました。キーを長押ししてMod-Tapをお試しください。`,
          });
          onDetectedCloseRef.current();
        }),
        onDeviceConnectionChanged((connected) => {
          setStatus((prev) => ({ ...prev, deviceConnected: connected }));
          setNotice({
            tone: connected ? 'success' : 'warn',
            text: connected
              ? 'テンキーが再接続されました。'
              : 'テンキーとの接続が一時的に途切れました。電源を入れてキーを押すと自動で再接続します。',
          });
        }),
        onLayerChanged((ev) => {
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
        }),
        onProfileAutoSwitched((ev) => {
          setConfig((prev) =>
            prev ? { ...prev, activeProfileId: ev.profileId } : prev,
          );
          setNotice({
            tone: 'info',
            text: `「${ev.appName}」を検出したため、プロファイルを「${ev.profileName}」に切り替えました。`,
          });
        }),
        onDeviceActivity((ev) => {
          setLastActivity(ev);
          setStatus((prev) => ({ ...prev, deviceConnected: true }));
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
          if (ev.keyId && ev.keyId !== 'num' && !isLockedSharedKey(ev.keyId)) {
            setSelectedKeyId(ev.keyId);
          }
        }),
        onKeyDebug((ev) => {
          setLastDebugEvent(ev);
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
          // 稼働中または登録済みテンキー由来（一時停止中含む）であればUI上で確実に選択（共有固定キーは除外）
          if (
            (ev.active || ev.fromTargetDevice) &&
            ev.matchedKeyId &&
            ev.matchedKeyId !== 'num' &&
            !isLockedSharedKey(ev.matchedKeyId)
          ) {
            setSelectedKeyId(ev.matchedKeyId);
          }
        }),
        onActionError((message) => {
          setNotice({
            tone: 'error',
            text: toFriendlyError(message, 'アクションを実行できませんでした。'),
          });
        }),
      ]);
      // StrictMode 等でアンマウント済みなら即座に解除（二重購読・リーク防止）
      if (!mounted) {
        listeners.forEach((fn) => fn());
        return;
      }
      unlisteners.push(...listeners);

      try {
        const [loadedCfg, loadedStatus, startupNotice] = await Promise.all([
          getConfig(),
          getEngineStatus(),
          getStartupNotice(),
        ]);
        if (!mounted) return;
        setConfig(loadedCfg);
        setStatus(loadedStatus);
        setBaseLayer(loadedStatus.baseLayer);
        setActiveLayerState(loadedStatus.activeLayer);
        if (startupNotice) {
          setNotice({ tone: 'warn', text: startupNotice });
        } else if (!loadedCfg.selectedDevicePath) {
          setNotice({
            tone: 'info',
            text: '左下のデバイスカードをクリックし、Bluetoothテンキーを1回押して登録してください。',
          });
        }
      } catch (err) {
        if (mounted) {
          setNotice({
            tone: 'error',
            text: toFriendlyError(err, '設定の読み込みに失敗しました。アプリを再起動してください。'),
          });
        }
      }
    })();

    return () => {
      mounted = false;
      unlisteners.forEach((fn) => fn());
      if (saveTimerRef.current !== null) {
        window.clearTimeout(saveTimerRef.current);
        saveTimerRef.current = null;
      }
    };
  }, []);

  // 予約中のデバウンス保存をキャンセルする
  const cancelScheduledSave = useCallback(() => {
    if (saveTimerRef.current !== null) {
      window.clearTimeout(saveTimerRef.current);
      saveTimerRef.current = null;
      setSaving(false);
    }
  }, []);

  // デバウンス付き自動保存
  const scheduleSave = useCallback((nextCfg: AppConfig) => {
    setConfig(nextCfg);
    setSaving(true);
    if (saveTimerRef.current !== null) {
      window.clearTimeout(saveTimerRef.current);
    }
    saveTimerRef.current = window.setTimeout(async () => {
      saveTimerRef.current = null;
      try {
        await saveConfig(nextCfg);
      } catch (err) {
        setNotice({
          tone: 'error',
          text: toFriendlyError(err, '設定を保存できませんでした。'),
        });
      } finally {
        setSaving(false);
      }
    }, 280);
  }, []);

  return {
    config,
    setConfig,
    status,
    setStatus,
    baseLayer,
    setBaseLayer,
    activeLayer,
    setActiveLayerState,
    selectedKeyId,
    setSelectedKeyId,
    liveEvent,
    lastActivity,
    setLastActivity,
    lastDebugEvent,
    setLastDebugEvent,
    notice,
    setNotice,
    saving,
    scheduleSave,
    cancelScheduledSave,
  };
}
