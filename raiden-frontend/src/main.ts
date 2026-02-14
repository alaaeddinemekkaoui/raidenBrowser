import { invoke } from '@tauri-apps/api/core';
import { AddressBar } from './components/AddressBar';
import { BrowserView } from './components/BrowserView';
import { TabsView } from './components/Tabs';
import { Toolbar } from './components/Toolbar';
import '../styles/main.css';

// Browser state
interface Tab {
    id: number;
    title: string;
    url: string;
    history: string[];
    historyIndex: number;
}

interface NavigationResponse {
    success: boolean;
    url: string;
    message: string;
}

interface HistoryItem {
    url: string;
    title: string;
    timestamp: string;
    visit_count: number;
}

interface Settings {
    theme: string;
    search_engine: string;
    startup_page: string;
    font_size: string;
}

let tabs: Tab[] = [];
let activeTab: Tab | null = null;
let currentTheme = localStorage.getItem('theme') || 'dark';
let currentEngine = localStorage.getItem('searchEngine') || 'google';

let addressBar: AddressBar | null = null;
let browserView: BrowserView | null = null;
let tabsView: TabsView | null = null;
let toolbar: Toolbar | null = null;

const statusBar = () => document.getElementById('status-bar');
const internalPage = () => document.getElementById('internal-page');

function setStatus(text: string): void {
    const bar = statusBar();
    if (bar) {
        bar.textContent = text;
    }
}

function applyTheme(theme: string): void {
    currentTheme = theme;
    document.body.className = `theme-${theme}`;
    localStorage.setItem('theme', theme);
}

function isInternalUrl(url: string): boolean {
    return url.startsWith('raiden://');
}

function getInternalRoute(url: string): string {
    return url.replace('raiden://', '').replace(/^\/+/, '') || 'about';
}

function setInternalVisible(visible: boolean): void {
    const panel = internalPage();
    if (!panel) return;
    panel.classList.toggle('hidden', !visible);
    browserView?.setVisible(!visible);
}

async function renderInternalPage(route: string): Promise<void> {
    const panel = internalPage();
    if (!panel) return;

    if (route === 'history') {
        let items: HistoryItem[] = [];
        try {
            items = await invoke<HistoryItem[]>('get_history');
        } catch (error) {
            console.error('Failed to load history:', error);
        }

        const list = items.length
            ? items.slice().reverse().map(item => {
                const title = item.title || item.url;
                return `
                    <li>
                        <div class="item-title">${escapeHtml(title)}</div>
                        <div class="item-meta">${escapeHtml(item.url)} · ${escapeHtml(item.timestamp)}</div>
                    </li>
                `;
            }).join('')
            : '<li><div class="item-title">No history yet.</div></li>';

        panel.innerHTML = `
            <div class="panel">
                <div class="muted">Raiden</div>
                <h1>History</h1>
                <ul class="list">${list}</ul>
            </div>
        `;
        return;
    }

    if (route === 'settings') {
        let settings: Settings | null = null;
        try {
            settings = await invoke<Settings>('get_settings');
        } catch (error) {
            console.error('Failed to load settings:', error);
        }

        const theme = settings?.theme || currentTheme;
        const engine = settings?.search_engine || currentEngine;
        const startup = settings?.startup_page || 'raiden://about';
        const fontSize = settings?.font_size || 'medium';

        panel.innerHTML = `
            <div class="panel">
                <div class="muted">Raiden</div>
                <h1>Settings</h1>
                <div class="settings-grid">
                    <label class="settings-field">
                        <span>Theme</span>
                        <select id="setting-theme">
                            <option value="dark" ${theme === 'dark' ? 'selected' : ''}>Dark</option>
                            <option value="light" ${theme === 'light' ? 'selected' : ''}>Light</option>
                        </select>
                    </label>
                    <label class="settings-field">
                        <span>Search Engine</span>
                        <select id="setting-engine">
                            <option value="google" ${engine === 'google' ? 'selected' : ''}>Google</option>
                            <option value="duckduckgo" ${engine === 'duckduckgo' ? 'selected' : ''}>DuckDuckGo</option>
                            <option value="bing" ${engine === 'bing' ? 'selected' : ''}>Bing</option>
                        </select>
                    </label>
                    <label class="settings-field">
                        <span>Startup Page</span>
                        <select id="setting-startup">
                            <option value="raiden://about" ${startup === 'raiden://about' ? 'selected' : ''}>About</option>
                            <option value="raiden://history" ${startup === 'raiden://history' ? 'selected' : ''}>History</option>
                            <option value="about:blank" ${startup === 'about:blank' ? 'selected' : ''}>Blank</option>
                        </select>
                    </label>
                    <label class="settings-field">
                        <span>Font Size</span>
                        <select id="setting-font">
                            <option value="small" ${fontSize === 'small' ? 'selected' : ''}>Small</option>
                            <option value="medium" ${fontSize === 'medium' ? 'selected' : ''}>Medium</option>
                            <option value="large" ${fontSize === 'large' ? 'selected' : ''}>Large</option>
                        </select>
                    </label>
                </div>
                <button class="settings-save" id="settings-save">Save Settings</button>
            </div>
        `;

        const saveButton = document.getElementById('settings-save');
        if (saveButton instanceof HTMLButtonElement) {
            saveButton.addEventListener('click', async () => {
                const themeSelect = document.getElementById('setting-theme') as HTMLSelectElement | null;
                const engineSelect = document.getElementById('setting-engine') as HTMLSelectElement | null;
                const startupSelect = document.getElementById('setting-startup') as HTMLSelectElement | null;
                const fontSelect = document.getElementById('setting-font') as HTMLSelectElement | null;

                const nextTheme = themeSelect?.value || theme;
                const nextEngine = engineSelect?.value || engine;
                const nextStartup = startupSelect?.value || startup;
                const nextFont = fontSelect?.value || fontSize;

                try {
                    await invoke('save_settings', {
                        theme: nextTheme,
                        search_engine: nextEngine,
                        startup_page: nextStartup,
                        font_size: nextFont
                    });
                    applyTheme(nextTheme);
                    currentEngine = nextEngine;
                    setStatus('Settings saved');
                } catch (error) {
                    console.error('Failed to save settings:', error);
                    setStatus('Settings save failed');
                }
            });
        }
        return;
    }

    panel.innerHTML = `
        <div class="panel">
            <div class="muted">Raiden Browser</div>
            <h1>Version 0.1</h1>
            <p>Powered by Rust ⚡</p>
            <p>Desktop shell built with Tauri and WebView.</p>
        </div>
    `;
}

function syncNavButtons(): void {
    const canGoBack = !!activeTab && activeTab.historyIndex > 0;
    const canGoForward = !!activeTab && activeTab.historyIndex < activeTab.history.length - 1;
    toolbar?.setNavState(canGoBack, canGoForward);
}

document.addEventListener('DOMContentLoaded', async () => {
    document.body.className = `theme-${currentTheme}`;

    const toolbarRoot = document.querySelector('.toolbar');
    const addressRoot = document.querySelector('.address-bar');
    const tabsRoot = document.getElementById('tabs-bar');
    const viewRoot = document.querySelector('.content');
    const menuButton = document.getElementById('menu-button');
    const tabAddButton = document.getElementById('tab-add');

    if (toolbarRoot instanceof HTMLElement) {
        toolbar = new Toolbar(toolbarRoot, {
            onBack: goBack,
            onForward: goForward,
            onReload: reload,
            onHome: goHome,
        });
    }

    if (addressRoot instanceof HTMLElement) {
        addressBar = new AddressBar(addressRoot, (value) => void loadAddress(value));
    }

    if (tabsRoot instanceof HTMLElement) {
        tabsView = new TabsView(
            tabsRoot,
            (id) => selectTab(id),
            (id) => void closeTab(id)
        );
    }

    if (viewRoot instanceof HTMLElement) {
        browserView = new BrowserView(viewRoot);
    }

    if (menuButton instanceof HTMLButtonElement) {
        menuButton.addEventListener('click', toggleMenu);
    }

    if (tabAddButton instanceof HTMLButtonElement) {
        tabAddButton.addEventListener('click', () => void newTab());
    }

    document.querySelectorAll('[data-action]').forEach((item) => {
        item.addEventListener('click', () => {
            const action = (item as HTMLElement).dataset.action;
            if (!action) return;
            if (action === 'toggle-theme') {
                void toggleTheme();
                toggleMenu();
                return;
            }
            void navigateTo(action);
            toggleMenu();
        });
    });
    
    try {
        const settings = await invoke<Settings>('get_settings');
        applyTheme(settings.theme);
        currentEngine = settings.search_engine;
    } catch (error) {
        console.error('Failed to load settings:', error);
    }

    document.addEventListener('keydown', (e) => {
        if (e.ctrlKey && e.key === 't') {
            e.preventDefault();
            newTab();
        }
        if (e.ctrlKey && e.key.toLowerCase() === 'l') {
            e.preventDefault();
            addressBar?.focus();
        }
    });

    document.addEventListener('click', (e: any) => {
        const menu = document.getElementById('menu-dropdown');
        if (menu && !e.target.closest('.menu-dropdown') && !e.target.closest('.menu-btn')) {
            menu.style.display = 'none';
        }
    });

    try {
        const existingTabs = await invoke<Tab[]>('get_tabs');
        if (existingTabs.length > 0) {
            tabs = existingTabs.map(tab => ({
                id: tab.id,
                title: tab.title,
                url: tab.url,
                history: tab.url ? [tab.url] : [],
                historyIndex: tab.url ? 0 : -1
            }));
            selectTab(existingTabs[0].id);
        } else {
            await newTab('raiden://about');
        }
    } catch (error) {
        console.error('Failed to load tabs:', error);
        await newTab('raiden://about');
    }
});

async function newTab(url: string = 'about:blank'): Promise<void> {
    try {
        const created = await invoke<Tab>('create_tab', { url });
        const tab: Tab = {
            id: created.id,
            title: created.title,
            url: created.url,
            history: [],
            historyIndex: -1
        };
        tabs.push(tab);
        renderTabs();
        selectTab(tab.id);
    } catch (error) {
        console.error('Failed to create tab:', error);
    }
}

function selectTab(tabId: number): void {
    activeTab = tabs.find(t => t.id === tabId) || null;
    if (activeTab) {
        renderTabs();
        const currentUrl = activeTab.url || 'about:blank';
        if (isInternalUrl(currentUrl)) {
            setInternalVisible(true);
            void renderInternalPage(getInternalRoute(currentUrl));
        } else {
            setInternalVisible(false);
            browserView?.setUrl(currentUrl);
        }
        addressBar?.setValue(currentUrl === 'about:blank' ? '' : currentUrl);
        setStatus(currentUrl || 'Ready');
        syncNavButtons();
    }
}

async function closeTab(tabId: number): Promise<void> {
    const index = tabs.findIndex(t => t.id === tabId);
    if (index !== -1) {
        tabs.splice(index, 1);
    }
    
    try {
        await invoke('close_tab', { id: tabId });
    } catch (error) {
        console.error('Failed to close tab:', error);
    }

    if (tabs.length === 0) {
        await newTab('raiden://about');
    } else if (activeTab && activeTab.id === tabId) {
        selectTab(tabs[Math.min(index, tabs.length - 1)].id);
    } else {
        renderTabs();
    }
}

function renderTabs(): void {
    if (!tabsView) return;
    const items = tabs.map((tab) => ({
        id: tab.id,
        title: getTabTitle(tab.url),
        isActive: activeTab?.id === tab.id
    }));
    tabsView.render(items);
}

function getTabTitle(url: string): string {
    if (!url) return 'New Tab';
    if (url === 'raiden://about') return 'About';
    if (url === 'raiden://history') return 'History';
    if (url === 'raiden://settings') return 'Settings';
    if (url.startsWith('http')) {
        try {
            return new URL(url).hostname || url;
        } catch {
            return url;
        }
    }
    return url;
}

async function toggleTheme(): Promise<void> {
    currentTheme = currentTheme === 'dark' ? 'light' : 'dark';
    localStorage.setItem('theme', currentTheme);
    document.body.className = `theme-${currentTheme}`;
    
    try {
        await invoke('save_settings', {
            theme: currentTheme,
            searchEngine: currentEngine
        });
    } catch (error) {
        console.error('Failed to save settings:', error);
    }
    
    toggleMenu();
}

function goBack(): void {
    if (activeTab && activeTab.historyIndex > 0) {
        activeTab.historyIndex--;
        loadFromHistory();
    }
}

function goForward(): void {
    if (activeTab && activeTab.historyIndex < activeTab.history.length - 1) {
        activeTab.historyIndex++;
        loadFromHistory();
    }
}

function loadFromHistory(): void {
    if (activeTab) {
        const url = activeTab.history[activeTab.historyIndex];
        if (isInternalUrl(url)) {
            setInternalVisible(true);
            void renderInternalPage(getInternalRoute(url));
        } else {
            setInternalVisible(false);
            browserView?.setUrl(url);
        }
        addressBar?.setValue(url);
        setStatus(url);
        syncNavButtons();
    }
}

function reload(): void {
    if (activeTab?.url) {
        browserView?.setUrl(activeTab.url);
        setStatus(`Reloaded ${activeTab.url}`);
    }
}

function goHome(): void {
    if (activeTab) {
        void navigateTo('about');
    }
}

async function loadAddress(rawValue?: string): Promise<void> {
    let url = rawValue ?? '';
    if (!url) {
        url = '';
    }
    url = url.trim();
    
    if (!url) return;
    
    if (activeTab) {
        try {
            const response = await invoke<NavigationResponse>('navigate', {
                url,
                tab_id: activeTab.id
            });

            if (!response.success) {
                console.error('Navigation failed:', response.message);
                return;
            }

            activeTab.url = response.url;
            if (activeTab.history[activeTab.history.length - 1] !== response.url) {
                activeTab.history.push(response.url);
                activeTab.historyIndex = activeTab.history.length - 1;
            }
            if (isInternalUrl(response.url)) {
                setInternalVisible(true);
                await renderInternalPage(getInternalRoute(response.url));
            } else {
                setInternalVisible(false);
                browserView?.setUrl(response.url);
            }
            setStatus(response.url);
            syncNavButtons();
        } catch (error) {
            console.error('Failed to navigate:', error);
        }
    }
}

async function navigateTo(page: string): Promise<void> {
    if (activeTab) {
        try {
            const response = await invoke<NavigationResponse>('navigate', {
                url: `raiden://${page}`,
                tab_id: activeTab.id
            });

            if (!response.success) {
                console.error('Navigation failed:', response.message);
                return;
            }

            activeTab.url = response.url;
            if (isInternalUrl(response.url)) {
                setInternalVisible(true);
                await renderInternalPage(getInternalRoute(response.url));
            } else {
                setInternalVisible(false);
                browserView?.setUrl(response.url);
            }
            addressBar?.setValue('');
            setStatus(response.url);
        } catch (error) {
            console.error('Failed to navigate:', error);
        }
    }
    if (document.getElementById('menu-dropdown')?.style.display !== 'none') {
        toggleMenu();
    }
}

function guestMode(): void {
    alert('Guest mode is active. Browse without storing sensitive data.');
}

function toggleMenu(): void {
    const menu = document.getElementById('menu-dropdown');
    if (menu) {
        menu.style.display = menu.style.display === 'none' ? 'block' : 'none';
    }
}

function escapeHtml(text: string): string {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Make functions globally available for now
declare global {
    function newTab(url?: string): Promise<void>;
    function selectTab(tabId: number): void;
    function closeTab(tabId: number): Promise<void>;
    function toggleTheme(): Promise<void>;
    function goBack(): void;
    function goForward(): void;
    function reload(): void;
    function goHome(): void;
    function loadAddress(): Promise<void>;
    function navigateTo(page: string): Promise<void>;
    function guestMode(): void;
    function toggleMenu(): void;
}

(window as any).newTab = newTab;
(window as any).selectTab = selectTab;
(window as any).closeTab = closeTab;
(window as any).toggleTheme = toggleTheme;
(window as any).goBack = goBack;
(window as any).goForward = goForward;
(window as any).reload = reload;
(window as any).goHome = goHome;
(window as any).loadAddress = loadAddress;
(window as any).navigateTo = navigateTo;
(window as any).guestMode = guestMode;
(window as any).toggleMenu = toggleMenu;
