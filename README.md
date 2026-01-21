# FluxJSON

<div align="center">

**大容量JSONの高速表示・編集と直感的なデータ変換フロー構築ツール**

[![Tauri](https://img.shields.io/badge/Tauri-2.0-blue.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.92.0-orange.svg)](https://www.rust-lang.org/)
[![Svelte](https://img.shields.io/badge/Svelte-5.0-red.svg)](https://svelte.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.6-blue.svg)](https://www.typescriptlang.org/)

</div>

---

## 📖 概要

FluxJSONはJSONの可視化とデータ構造の変換・抽出を実現するWindowsデスクトップアプリケーションです。

### 主な特徴

- **⚡ High Performance**: 数百MBのJSONでもフリーズしないサクサクした操作感
- **👀 High Visibility**: ツリー形式とテーブル形式（表形式）の使い分けによる高い視認性
- **🔄 No-Code Transformation**: プログラミング不要で「データの形」を変えられる自動変換フロー

### ターゲット業務

- APIレスポンス（大容量）のデバッグ
- 特定項目の抽出・変換検証
- JSON設定ファイルの編集
- データの可視化
- CSVへの変換

---

## 🛠️ 技術スタック

### コア技術

| カテゴリ | 技術 | 用途 |
|:---------|:-----|:-----|
| **Framework** | [Tauri 2.0](https://tauri.app/) | デスクトップアプリケーションフレームワーク |
| **Backend** | [Rust 1.92.0](https://www.rust-lang.org/) | 高速なJSON処理とデータ変換ロジック |
| **Frontend** | [Svelte 5.0](https://svelte.dev/) | リアクティブUIフレームワーク |
| **Language** | [TypeScript 5.6](https://www.typescriptlang.org/) | 型安全なフロントエンド開発 |
| **Build Tool** | [Vite 6.0](https://vitejs.dev/) | 高速なビルドツール |

### 主要な依存関係

#### Rust（バックエンド）
- `serde_json` - JSON操作
- `csv` - CSVパース
- `tokio` - 非同期ランタイム

#### JavaScript/TypeScript（フロントエンド）
- `@tauri-apps/api` - Tauri JavaScript API
- `@sveltejs/kit` - SvelteKit フレームワーク
- Virtual Scrolling Library（予定） - 巨大リスト描画最適化

---

## 🚀 環境構築

### 前提条件

- **Windows 10/11** (64-bit)
- **Node.js** 18.0 以上
- **Rust** 1.70 以上
- **Visual Studio C++ Build Tools**（Tauri のビルドに必要）

### 1. 自動セットアップ（推奨）

プロジェクトに含まれる自動セットアップスクリプトを使用します：

```powershell
# プロジェクトディレクトリに移動
cd .\FluxJSON

# セットアップスクリプトを実行（PowerShell管理者権限不要）
powershell -ExecutionPolicy Bypass -File setup-environment.ps1
```

このスクリプトは以下を自動的にチェック・インストールします：
- ✅ Node.js のバージョン確認
- ✅ Rust と Cargo のインストール
- ✅ Visual Studio C++ Build Tools の確認
- ✅ Tauri CLI のインストール

### 2. 手動セットアップ

自動セットアップがうまく行かない場合は、以下の手順で手動インストールしてください。

#### 2.1 Node.js のインストール

```powershell
# winget を使用する場合
winget install OpenJS.NodeJS.LTS

# または https://nodejs.org/ からダウンロード
```

#### 2.2 Rust のインストール

```powershell
# winget を使用する場合（推奨）
winget install --id Rustlang.Rustup -e

# または https://rustup.rs/ からダウンロード
```

インストール後、PowerShell を再起動して環境変数を反映してください。

#### 2.3 Visual Studio C++ Build Tools のインストール

Tauri のネイティブビルドに必要です。

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) にアクセス
2. 「Build Tools for Visual Studio」をダウンロード
3. インストーラーで「C++ build tools」ワークロードを選択してインストール

#### 2.4 環境確認

すべてのツールが正しくインストールされているか確認します：

```powershell
node --version    # v24.11.1 など
rustc --version   # rustc 1.92.0 など
cargo --version   # cargo 1.92.0 など
```

### 3. プロジェクトのセットアップ

```powershell
# 依存関係のインストール
npm install

# 開発サーバーの起動
npm run tauri dev
```

初回起動時は、Rust の依存関係（約400個のクレート）をダウンロード・コンパイルするため、数分かかります。2回目以降は高速に起動します。

### 4. トラブルシューティング

#### "failed to run 'cargo metadata' ... program not found" エラー

Rust（cargo）がインストールされているものの、実行パスが通っていない場合に発生します。

**解決策 1: ターミナルの再起動（推奨）**
Visual Studio Code または使用しているターミナルを一度完全に終了し、再度開いてください。

**解決策 2: PATHの手動更新**
PowerShellで以下を実行し、現在のセッションにパスを一時的に追加します：
```powershell
$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
npm run tauri dev
```

---

## 📦 開発コマンド

| コマンド | 説明 |
|:---------|:-----|
| `npm run tauri dev` | 開発サーバー起動（ホットリロード有効） |
| `npm run tauri build` | プロダクションビルド（実行ファイル生成） |
| `npm run dev` | フロントエンドのみ開発サーバー起動 |
| `npm run build` | フロントエンドのビルド |
| `npm run check` | TypeScript 型チェック |
| `npm run check:watch` | TypeScript 型チェック（ウォッチモード） |

---

## 🏗️ プロジェクト構造

```
FluxJSON/
├── src/                          # Svelte フロントエンドコード
│   ├── lib/                      # 共有コンポーネント・ユーティリティ
│   ├── routes/                   # SvelteKit ルート
│   └── app.html                  # HTMLテンプレート
├── src-tauri/                    # Rust バックエンドコード
│   ├── src/
│   │   ├── main.rs              # Tauri エントリーポイント
│   │   ├── commands/            # Tauri コマンド（予定）
│   │   ├── pipeline/            # データ変換エンジン（予定）
│   │   └── utils/               # ユーティリティ（予定）
│   ├── Cargo.toml               # Rust 依存関係
│   └── tauri.conf.json          # Tauri 設定
├── static/                       # 静的アセット
├── package.json                  # Node.js 依存関係
├── vite.config.js               # Vite ビルド設定
├── svelte.config.js             # Svelte 設定
├── tsconfig.json                # TypeScript 設定
└── setup-environment.ps1        # 環境セットアップスクリプト
```

---

## 🎯 主要機能（予定）

### 表示・閲覧機能
- **ツリービュー**: JSONの階層構造を折りたたみ可能な形式で表示
- **テーブルビュー**: 配列データをスプレッドシート形式で一覧表示（ソート・フィルタ対応）
- **テキストビュー**: 生のJSONテキストを表示（シンタックスハイライト対応）
- **仮想スクロール**: 巨大なリストでも表示範囲のみを描画し、メモリ効率化

### 編集・変換機能
- **データパイプライン**: 複数の変換ステップを組み合わせた自動変換フロー
- **キーの一括置換**: 指定したキー名を全データに対して一括変更
- **特定項目の抽出**: 複雑な階層から必要なデータのみをフィルタリング
- **値の一括編集**: 正規表現を用いた検索・置換、データ型の変換

### ファイル操作
- **CSVインポート**: CSVを読み込み、JSON構造へ変換
- **エクスポート**: JSON/CSV形式での出力
- **ドラッグ&ドロップ**: ファイルを直接投入して開く

---

## 🎨 推奨IDE設定

[Visual Studio Code](https://code.visualstudio.com/) + 以下の拡張機能：

- [Svelte for VS Code](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode)
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
- [Error Lens](https://marketplace.visualstudio.com/items?itemName=usernamehw.errorlens)（推奨）

---

## 📝 ライセンス

MIT License

---

## 🤝 コントリビューション

現在、このプロジェクトは開発初期段階です。issue や PR は歓迎します！

---

## 📚 参考資料

- [Tauri Documentation](https://tauri.app/)
- [Svelte Documentation](https://svelte.dev/)
- [Rust Documentation](https://doc.rust-lang.org/)
- [SvelteKit Documentation](https://kit.svelte.dev/)

---
