# Voz do Mac como microfone do Windows

Por padrão, a voz da chamada sai nas caixas de som do Windows controlado. Com um
cabo de áudio virtual, ela pode entrar como microfone em qualquer programa.
Disponível a partir da versão 1.5.10 do AllDesk **no Windows**.

## Preparar o Windows (uma vez)

1. Instale um cabo de áudio virtual, como o VB-CABLE (<https://vb-audio.com/Cable/>),
   e reinicie o computador. Ele cria a saída **CABLE Input** e o microfone
   **CABLE Output**.
2. Em Configurações → Sistema → Som, confira se a saída e o microfone padrão
   continuam sendo os de antes; o instalador pode trocá-los.
3. No AllDesk, abra Configurações → Geral → **Saída da voz recebida em chamadas**
   e escolha **CABLE Input**.
4. No programa que recebe o comando, escolha **CABLE Output** como microfone.

## Usar

1. No Mac, conecte ao Windows com **Desativar som** desmarcado.
2. Na barra da sessão, abra **Chat → Chamada de voz** e aceite no Windows.
3. Fale.

Para voltar às caixas de som, escolha **Padrão do sistema** na mesma opção. Pode
ser durante a chamada.

## Se o programa não deixa escolher o microfone

Defina **CABLE Output** como microfone padrão do Windows. Nesse caso, o AllDesk
também o usaria como microfone da chamada e você ouviria a própria voz. Para
evitar, durante a chamada clique em **Audio input** na janela do AllDesk no
Windows e escolha o microfone físico.
