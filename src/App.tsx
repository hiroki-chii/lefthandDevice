// LeftHand Numpad — メインアプリケーション（案A-2 ウォームニュートラル）

import { useCallback, useState } from 'react';
import { ActionDetailModal } from './components/ActionDetailModal';
import { DeviceModal } from './components/DeviceModal';
import { FloatingEditorBar } from './components/FloatingEditorBar';
import { Header } from './components/Header';
import { NumpadGrid } from './components/NumpadGrid';
import { ResetAllModal } from './components/ResetAllModal';
import { ResetKeysModal } from './components/ResetKeysModal';
import { Sidebar } from './components/Sidebar';
import { ToastBanner } from './components/ToastBanner';
import { useAppEngine } from './hooks/useAppEngine';
import { useTheme } from './hooks/useTheme';
import { toFriendlyError } from './lib/friendlyError';
import {
  cancelDeviceDetect,
  checkDeviceConnection,
  listDevices,
  resetAllSettings,
  resetKeyLayout,
  selectDevice,
  setActiveLayer,
  setActiveProfile,
  setMiniOverlayVisible,
  setPaused,
  startDeviceDetect,
} from './lib/tauriApi';
import {
  emptyKeyBinding,
  isLockedSharedKey,
  NUMPAD_KEYS,
  type ConnectionCheckResult,
  type InputDeviceInfo,
  type KeyBinding,
  type Profile,
  type ResetKeysScope,
  type ThemeMode,
} from './types/config';

export default function App() {
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [deviceModalOpen, setDeviceModalOpen] = useState(false);
  const [devices, setDevices] = useState<InputDeviceInfo[]>([]);
  const [devicesLoading, setDevicesLoading] = useState(false);
  const [checkResult, setCheckResult] = useState<ConnectionCheckResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [resetModalOpen, setResetModalOpen] = useState(false);
  const [resettingKeys, setResettingKeys] = useState(false);
  const [resetAllModalOpen, setResetAllModalOpen] = useState(false);
  const [resettingAll, setResettingAll] = useState(false);
  const [detailModal, setDetailModal] = useState<{
    slot: 'tap' | 'hold';
    mode: 'macro' | 'launchApp';
  } | null>(null);

  const handleCloseDeviceModal = useCallback(() => {
    setDeviceModalOpen(false);
  }, []);

  const {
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
  } = useAppEngine({ onDeviceDetectedCloseModal: handleCloseDeviceModal });

  // テーマ適用（ライト / ダーク / システム）
  useTheme(config?.theme ?? 'light');

  const refreshDevices = useCallback(async () => {
    setDevicesLoading(true);
    try {
      const list = await listDevices();
      setDevices(list);
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'デバイス一覧の取得に失敗しました。'),
      });
    } finally {
      setDevicesLoading(false);
    }
  }, []);

  const runConnectionCheck = useCallback(async (showToast: boolean) => {
    setChecking(true);
    try {
      const res = await checkDeviceConnection();
      setCheckResult(res);
      setStatus((prev) => ({
        ...prev,
        deviceConnected: res.osConnected,
        hookActive: res.hookActive,
        paused: res.paused,
      }));
      if (showToast) {
        const tone = !res.hasRegisteredDevice
          ? 'info'
          : res.osConnected && res.hookActive
            ? res.paused
              ? 'warn'
              : 'success'
            : 'warn';
        setNotice({ tone, text: res.summary });
      }
    } catch (err) {
      if (showToast) {
        setNotice({
          tone: 'error',
          text: toFriendlyError(err, '接続確認を実行できませんでした。'),
        });
      }
    } finally {
      setChecking(false);
    }
  }, []);

  const handleOpenDeviceModal = () => {
    setDeviceModalOpen(true);
    void refreshDevices();
    void runConnectionCheck(false);
  };

  const handleSelectDevice = async (dev: InputDeviceInfo | null) => {
    try {
      const st = await selectDevice(dev?.devicePath ?? null, dev?.displayName ?? null);
      setStatus(st);
      setConfig((prev) =>
        prev
          ? {
              ...prev,
              selectedDevicePath: dev?.devicePath ?? null,
              selectedDeviceName: dev?.displayName ?? null,
            }
          : prev,
      );
      setNotice({
        tone: dev ? 'success' : 'info',
        text: dev
          ? `「${dev.displayName}」を対象テンキーに設定しました。`
          : '対象テンキーの登録を解除しました。',
      });
      setDeviceModalOpen(false);
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'デバイスの登録に失敗しました。'),
      });
    }
  };

  const handleStartDetect = async () => {
    try {
      const st = await startDeviceDetect();
      setStatus(st);
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, '自動検出を開始できませんでした。'),
      });
    }
  };

  const handleCancelDetect = async () => {
    try {
      const st = await cancelDeviceDetect();
      setStatus(st);
    } catch {
      // キャンセル失敗は致命的ではないため握りつぶす
    }
  };

  const handleTogglePause = async () => {
    try {
      const st = await setPaused(!status.paused);
      setStatus(st);
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, '一時停止の切り替えに失敗しました。'),
      });
    }
  };

  const handleToggleMiniOverlay = async () => {
    if (!config) return;
    const nextVisible = !(config.showMiniOverlay ?? true);
    try {
      const saved = await setMiniOverlayVisible(nextVisible);
      setConfig((prev) =>
        prev
          ? {
              ...prev,
              showMiniOverlay: saved.showMiniOverlay,
              miniOverlayExpanded: saved.miniOverlayExpanded,
            }
          : saved,
      );
      setNotice({
        tone: 'info',
        text: saved.showMiniOverlay
          ? 'ミニ表示を有効にしました。メイン画面を閉じるか最小化すると右下に表示されます。'
          : 'ミニ表示を無効にしました。',
      });
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'ミニ表示の切り替えに失敗しました。'),
      });
    }
  };

  const handleSelectLayer = async (layerIdx: number) => {
    setBaseLayer(layerIdx);
    try {
      const next = await setActiveLayer(layerIdx);
      setActiveLayerState(next);
    } catch {
      setActiveLayerState(layerIdx);
    }
  };

  const handleSelectProfile = async (id: string) => {
    if (!config) return;
    setConfig({ ...config, activeProfileId: id });
    try {
      await setActiveProfile(id);
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'プロファイルの切り替えに失敗しました。'),
      });
    }
  };

  const handleCreateProfile = () => {
    if (!config) return;
    const base = config.profiles.find((p) => p.id === config.activeProfileId) ?? config.profiles[0];
    const id = `profile_${Date.now()}`;
    const nextProfile: Profile = {
      ...structuredClone(base),
      id,
      name: `新規プロファイル ${config.profiles.length + 1}`,
      targetApp: '',
    };
    scheduleSave({
      ...config,
      activeProfileId: id,
      profiles: [...config.profiles, nextProfile],
    });
  };

  const handleDuplicateProfile = (id: string) => {
    if (!config) return;
    const target = config.profiles.find((p) => p.id === id);
    if (!target) return;
    const newId = `profile_${Date.now()}`;
    const copy: Profile = {
      ...structuredClone(target),
      id: newId,
      name: `${target.name}（コピー）`,
    };
    scheduleSave({
      ...config,
      activeProfileId: newId,
      profiles: [...config.profiles, copy],
    });
  };

  const handleDeleteProfile = (id: string) => {
    if (!config || config.profiles.length <= 1) return;
    const remaining = config.profiles.filter((p) => p.id !== id);
    scheduleSave({
      ...config,
      activeProfileId: remaining[0].id,
      profiles: remaining,
    });
  };

  const handleRenameProfile = (id: string, name: string, commitIfEmpty = false) => {
    if (!config) return;
    const trimmed = name.trim();
    if (trimmed.length === 0 && !commitIfEmpty) {
      // 全消しして打ち直し中は保存せず、途中で「無題プロファイル」へ書き戻されるのを防ぐ
      cancelScheduledSave();
      setConfig({
        ...config,
        profiles: config.profiles.map((p) => (p.id === id ? { ...p, name } : p)),
      });
      return;
    }
    const finalName = trimmed.length === 0 ? '無題プロファイル' : name;
    scheduleSave({
      ...config,
      profiles: config.profiles.map((p) => (p.id === id ? { ...p, name: finalName } : p)),
    });
  };

  const handleUpdateTargetApp = (id: string, targetApp: string) => {
    if (!config) return;
    const nextProfiles = config.profiles.map((p) =>
      p.id === id ? { ...p, targetApp } : p,
    );
    scheduleSave({ ...config, profiles: nextProfiles });
  };

  const handleChangeTheme = (theme: ThemeMode) => {
    if (!config) return;
    scheduleSave({ ...config, theme });
  };

  const handleQuickRegisterDevice = async (devicePath: string, deviceName: string | null) => {
    try {
      const label = deviceName || '検出したテンキー';
      const st = await selectDevice(devicePath, label);
      setStatus(st);
      setBaseLayer(st.baseLayer);
      setActiveLayerState(st.activeLayer);
      setConfig((prev) =>
        prev
          ? {
              ...prev,
              selectedDevicePath: devicePath,
              selectedDeviceName: label,
            }
          : prev,
      );
      setNotice({
        tone: 'success',
        text: `「${label}」を登録しました。キーを押して動作をご確認ください。`,
      });
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'デバイスの登録に失敗しました。'),
      });
    }
  };

  const handleEnableSharedKeys = () => {
    if (!config) return;
    scheduleSave({ ...config, includeSharedKeys: true });
    setNotice({
      tone: 'info',
      text: '通常 Enter キーを対象に含めました。',
    });
  };

  const handleEnableTopRowDigits = () => {
    if (!config) return;
    scheduleSave({ ...config, includeTopRowDigits: true });
    setNotice({
      tone: 'info',
      text: '上段数字（0〜9）をテンキーとして扱う設定を有効にしました。',
    });
  };

  const handleSelectKey = useCallback((keyId: string) => {
    if (keyId === 'num' || isLockedSharedKey(keyId)) return;
    setSelectedKeyId(keyId);
  }, []);

  const handleChangeBinding = (nextBinding: KeyBinding) => {
    if (!config) return;
    const nextProfiles = config.profiles.map((p) => {
      if (p.id !== config.activeProfileId) return p;
      const nextLayers = p.layers.map((layer, idx) => {
        if (idx !== activeLayer) return layer;
        return {
          ...layer,
          keys: { ...layer.keys, [selectedKeyId]: nextBinding },
        };
      });
      return { ...p, layers: nextLayers };
    });
    scheduleSave({ ...config, profiles: nextProfiles });
  };

  const handleResetKeyLayout = async (scope: ResetKeysScope) => {
    if (!config) return;
    const targetProfile =
      config.profiles.find((p) => p.id === config.activeProfileId) ?? config.profiles[0];
    const targetLayer = targetProfile.layers[activeLayer] ?? targetProfile.layers[0];

    // 直前の編集のデバウンス保存が初期化結果を上書きしないようキャンセル
    cancelScheduledSave();

    setResettingKeys(true);
    try {
      const saved = await resetKeyLayout(targetProfile.id, scope, activeLayer);
      setConfig(saved);
      setResetModalOpen(false);
      const layerLabel = targetLayer.name.trim() || `Layer ${activeLayer}`;
      const message =
        scope === 'currentLayer'
          ? `「${layerLabel}」のキー配置を初期化しました。`
          : scope === 'allLayers'
            ? `「${targetProfile.name}」の全レイヤーのキー配置を初期化しました。`
            : `「${layerLabel}」のキーをすべて未設定にしました。`;
      setNotice({ tone: 'success', text: message });
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'キー配置を初期化できませんでした。'),
      });
    } finally {
      setResettingKeys(false);
    }
  };

  const handleResetAllSettings = async () => {
    // 直前の編集のデバウンス保存が初期化結果を上書きしないようキャンセル
    cancelScheduledSave();

    setResettingAll(true);
    try {
      const saved = await resetAllSettings();
      setConfig(saved);
      setBaseLayer(0);
      setActiveLayerState(0);
      setSelectedKeyId('7');
      setLastActivity(null);
      setLastDebugEvent(null);
      setCheckResult(null);
      setStatus((prev) => ({
        ...prev,
        paused: false,
        detecting: false,
        deviceConnected: false,
        activeLayer: 0,
        baseLayer: 0,
      }));
      setResetAllModalOpen(false);
      setNotice({
        tone: 'success',
        text: 'すべての設定を初期状態に戻しました。左下のデバイスカードからテンキーを再登録してください。',
      });
    } catch (err) {
      setNotice({
        tone: 'error',
        text: toFriendlyError(err, 'すべての設定を初期化できませんでした。'),
      });
    } finally {
      setResettingAll(false);
    }
  };

  // ローディング表示
  if (!config) {
    return (
      <div
        className="h-full w-full flex items-center justify-center p-6 text-xs"
        style={{ backgroundColor: 'var(--bg)', color: 'var(--muted)' }}
      >
        設定を読み込んでいます...
      </div>
    );
  }

  const activeProfile =
    config.profiles.find((p) => p.id === config.activeProfileId) ?? config.profiles[0];
  const currentLayer = activeProfile.layers[activeLayer] ?? activeProfile.layers[0];
  const selectedBinding = currentLayer.keys[selectedKeyId] ?? emptyKeyBinding();
  const isMomentaryLayer = activeLayer !== baseLayer;

  return (
    <div
      className="h-full w-full flex overflow-hidden"
      style={{ backgroundColor: 'var(--bg)', color: 'var(--text)' }}
    >
      <Sidebar
        profiles={config.profiles}
        activeProfileId={activeProfile.id}
        selectedDeviceName={config.selectedDeviceName}
        selectedDevicePath={config.selectedDevicePath}
        status={status}
        lastActivity={lastActivity}
        theme={config.theme}
        collapsed={sidebarCollapsed}
        mobileOpen={mobileMenuOpen}
        onToggleCollapse={() => setSidebarCollapsed((v) => !v)}
        onCloseMobile={() => setMobileMenuOpen(false)}
        onSelectProfile={(id) => void handleSelectProfile(id)}
        onCreateProfile={handleCreateProfile}
        onDuplicateProfile={handleDuplicateProfile}
        onDeleteProfile={handleDeleteProfile}
        onRenameProfile={handleRenameProfile}
        onUpdateTargetApp={handleUpdateTargetApp}
        onOpenDeviceModal={handleOpenDeviceModal}
        onQuickCheck={() => void runConnectionCheck(true)}
        onChangeTheme={handleChangeTheme}
        onTogglePause={() => void handleTogglePause()}
        onOpenResetAllModal={() => {
          setMobileMenuOpen(false);
          setResetAllModalOpen(true);
        }}
      />

      <main className="flex-1 flex flex-col min-w-0 h-full overflow-hidden">
        <Header
          profileName={activeProfile.name}
          layers={activeProfile.layers}
          activeLayer={activeLayer}
          isMomentaryLayer={isMomentaryLayer}
          paused={status.paused}
          hasDevice={Boolean(config.selectedDevicePath)}
          deviceConnected={status.deviceConnected}
          showMiniOverlay={config.showMiniOverlay ?? true}
          onOpenMobileMenu={() => setMobileMenuOpen(true)}
          onSelectLayer={(idx) => void handleSelectLayer(idx)}
          onOpenConnectionCheck={handleOpenDeviceModal}
          onToggleMiniOverlay={() => void handleToggleMiniOverlay()}
        />

        <ToastBanner notice={notice} onDismiss={() => setNotice(null)} />

        {/* 中央ビジュアルテンキー（狭高時でも上端を見切らず最上部までスクロール可能） */}
        <div className="flex-1 min-h-0 flex flex-col px-3 sm:px-6 py-4 overflow-y-auto subtle-scroll">
          <div className="w-full my-auto">
            <NumpadGrid
              keys={currentLayer.keys}
              selectedKeyId={selectedKeyId}
              liveEvent={liveEvent}
              lastDebugEvent={lastDebugEvent}
              paused={status.paused}
              hookActive={status.hookActive}
              deviceConnected={status.deviceConnected}
              activeLayerIndex={activeLayer}
              activeLayerName={currentLayer.name}
              isMomentaryLayer={isMomentaryLayer}
              onSelectKey={handleSelectKey}
              onOpenDeviceModal={handleOpenDeviceModal}
              onOpenResetModal={() => setResetModalOpen(true)}
              onEnableSharedKeys={handleEnableSharedKeys}
              onEnableTopRowDigits={handleEnableTopRowDigits}
              onQuickRegisterDevice={(path, name) => void handleQuickRegisterDevice(path, name)}
            />
          </div>
        </div>

        {/* 下部フローティング設定バー */}
        <FloatingEditorBar
          selectedKeyId={selectedKeyId}
          activeLayerIndex={activeLayer}
          binding={selectedBinding}
          saving={saving}
          onChange={handleChangeBinding}
          onOpenDetail={(slot, mode) => setDetailModal({ slot, mode })}
        />
      </main>

      <ActionDetailModal
        open={detailModal !== null}
        keyCode={NUMPAD_KEYS.find((k) => k.id === selectedKeyId)?.code ?? selectedKeyId}
        layerIndex={activeLayer}
        slot={detailModal?.slot ?? 'tap'}
        mode={detailModal?.mode ?? 'macro'}
        binding={selectedBinding}
        onClose={() => setDetailModal(null)}
        onApply={handleChangeBinding}
      />

      <DeviceModal
        open={deviceModalOpen}
        devices={devices}
        selectedPath={config.selectedDevicePath}
        detecting={status.detecting}
        loading={devicesLoading}
        checkResult={checkResult}
        checking={checking}
        lastActivity={lastActivity}
        lastDebugEvent={lastDebugEvent}
        includeSharedKeys={Boolean(config.includeSharedKeys)}
        includeTopRowDigits={Boolean(config.includeTopRowDigits)}
        onToggleIncludeSharedKeys={(enabled) =>
          scheduleSave({ ...config, includeSharedKeys: enabled })
        }
        onToggleIncludeTopRowDigits={(enabled) =>
          scheduleSave({ ...config, includeTopRowDigits: enabled })
        }
        onClose={() => setDeviceModalOpen(false)}
        onRefresh={() => void refreshDevices()}
        onRunCheck={() => void runConnectionCheck(false)}
        onSelect={(dev) => void handleSelectDevice(dev)}
        onStartDetect={() => void handleStartDetect()}
        onCancelDetect={() => void handleCancelDetect()}
      />

      <ResetKeysModal
        open={resetModalOpen}
        profileName={activeProfile.name}
        activeLayerIndex={activeLayer}
        activeLayerName={currentLayer.name}
        busy={resettingKeys}
        onClose={() => setResetModalOpen(false)}
        onConfirm={(scope) => void handleResetKeyLayout(scope)}
      />

      <ResetAllModal
        open={resetAllModalOpen}
        busy={resettingAll}
        onClose={() => setResetAllModalOpen(false)}
        onConfirm={() => void handleResetAllSettings()}
      />
    </div>
  );
}
