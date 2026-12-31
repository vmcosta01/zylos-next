// O clique no ícone abre o painel e dá à extensão acesso só a esta aba.
chrome.action.onClicked.addListener((aba) => chrome.sidePanel.open({ tabId: aba.id }));
