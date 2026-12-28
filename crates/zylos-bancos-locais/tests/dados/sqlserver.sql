-- Banco inventado para o teste `sqlserver_de_verdade`. Variáveis do sqlcmd: AGRUPAMENTO, SENHA_LEITOR e SENHA_ESCRITOR.
IF DB_ID('teste') IS NOT NULL
BEGIN
  ALTER DATABASE teste SET SINGLE_USER WITH ROLLBACK IMMEDIATE;
  DROP DATABASE teste;
END
GO
CREATE DATABASE teste COLLATE $(AGRUPAMENTO);
GO
IF SUSER_ID('leitor') IS NULL CREATE LOGIN leitor WITH PASSWORD='$(SENHA_LEITOR)';
IF SUSER_ID('escritor') IS NULL CREATE LOGIN escritor WITH PASSWORD='$(SENHA_ESCRITOR)';
GO
USE teste;
GO
CREATE TABLE clientes(id bigint primary key, nome nvarchar(80), valor decimal(18,2), nascimento datetime2(0), ativo bit, foto varbinary(max), obs nvarchar(max));
INSERT INTO clientes VALUES (9007199254740993,N'João d''Água \ 1',1234567890.12,'1980-02-29T10:20:30',1,CONVERT(varbinary(max),REPLICATE('ab',40),2),REPLICATE(CONVERT(nvarchar(max),N'ç'),20000));
INSERT INTO clientes VALUES (9007199254740994,'c1',1,null,0,null,null),(9007199254740995,'c2',2,null,0,null,null),(9007199254740996,'c3',3,null,0,null,null),(9007199254740997,'c4',4,null,0,null,null);
CREATE TABLE avulsa(a int,b nvarchar(100)); INSERT INTO avulsa VALUES (1,'x'),(2,'y'),(3,'z');
GO
CREATE VIEW visao_clientes AS SELECT nome FROM clientes;
GO
CREATE USER leitor FOR LOGIN leitor; CREATE USER escritor FOR LOGIN escritor;
ALTER ROLE db_datareader ADD MEMBER leitor; ALTER ROLE db_datareader ADD MEMBER escritor; GRANT UPDATE ON clientes TO escritor;
GO
