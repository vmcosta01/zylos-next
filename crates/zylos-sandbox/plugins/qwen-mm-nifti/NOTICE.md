Este plugin é um porte para Rust de partes do QwenLM/Qwen-MM-Plugins
(https://github.com/QwenLM/Qwen-MM-Plugins, commit eea016154bf6e85a9a2d45331e7ae4e786a412c1),
Copyright Alibaba Cloud / Qwen team, licença Apache-2.0 (texto em LICENSE).

Arquivos de origem: src/capabilities/nifti/qwen_mm_plugins_nifti/renderers/nifti.py (leitura e
renderização de fatias, volumes, janela de intensidade, textos) e
src/capabilities/nifti/qwen_mm_plugins_nifti/metadata.py (metadados do cabeçalho).

O leitor de NIfTI-1/NIfTI-2 (src/leitor.rs, src/afim.rs, src/orientacao.rs) porta trechos do
nibabel (https://github.com/nipy/nibabel, licença MIT, avisos de copyright em LICENSE-nibabel), e a formatação de
matrizes e percentis (src/arrayprint.rs, src/voxels.rs) porta trechos do NumPy
(https://github.com/numpy/numpy, licença BSD-3-Clause, Copyright (c) 2005-2025 NumPy Developers, texto em
LICENSE-numpy).

Modificações: reescrito em Rust para o zylos (F39.109); a equivalência com o original é
conferida pelo portão do zylos-assimilator contra as gravações em
crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti/ (lote 3) e
crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti_leitor/ (lote 7).
