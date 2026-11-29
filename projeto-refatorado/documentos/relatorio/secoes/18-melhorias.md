# 18. Possíveis melhorias

- Integração com um meio de pagamento real (PIX e cartão), com estorno automático no cancelamento.
- Ingresso com **QR Code** e uma tela de check-in pelo celular do organizador.
- Envio de e-mail com o comprovante, confirmação de cadastro e recuperação de senha.
- Remarcação para outra categoria, cobrando ou devolvendo a diferença de preço.
- Fila de espera para eventos esgotados: quando alguém cancela, o primeiro da fila é avisado (uso da
  estrutura de dados **fila**).
- Mapa de assentos com setores e formatos livres (desenhado pelo organizador).
- Busca e filtros de eventos por cidade, data e preço, e paginação das listas.
- Relatórios com gráficos de vendas por dia e exportação em planilha.
- Hospedagem permanente na AWS com domínio próprio, HTTPS, deploy automático pelo pipeline a cada
  versão aprovada e cópias de segurança automáticas do banco.
- Aplicativo para celular usando a mesma API REST do back-end.
