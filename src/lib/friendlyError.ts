// 内部エラー文字列をUIへそのまま出さず、分かりやすい日本語メッセージへ変換する

export function toFriendlyError(err: unknown, fallback: string): string {
  if (typeof err === 'string' && err.trim().length > 0) {
    // すでに日本語で書かれたバックエンドの安全メッセージはそのまま採用する
    if (/[\u3040-\u30ff\u4e00-\u9faf]/.test(err) && !/0x[0-9a-f]+|error\s+\d+|errno/i.test(err)) {
      return err;
    }
  }
  return fallback;
}
