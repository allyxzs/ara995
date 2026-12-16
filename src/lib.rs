//! ARA 995 · Simulação de Universos — mundos inteiros simulados em
//! detalhe crescente, 100% local em português.
//!
//! Universo DE BRINQUEDO, rotulado como tal: partículas/galáxias
//! simplificadas em 2D com gravidade newtoniana suavizada, expansão
//! por passo e níveis de detalhe (partícula → galáxia → sistema
//! estelar → planeta) com custo computacional estimado. Não é
//! cosmologia de verdade nem previsão física: é um modelo didático
//! determinístico para sentir como detalhe custa caro. Só stdlib,
//! nenhuma crate externa, servidor apenas em 127.0.0.1.

pub mod grafico;
pub mod json;
pub mod universo;
pub mod web;
