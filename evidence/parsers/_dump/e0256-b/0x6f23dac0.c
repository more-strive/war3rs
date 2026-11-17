
void FUN_6f23dac0(int param_1)

{
  uint uVar1;
  int iVar2;
  uint uVar3;
  int in_ECX;
  
  iVar2 = FUN_6f039860();
  FUN_6f039900(iVar2 + param_1);
  uVar1 = *(uint *)(in_ECX + 0x24c);
  uVar3 = FUN_6f039860();
  if (uVar1 < uVar3) {
    *(uint *)(in_ECX + 0x24c) = uVar3;
  }
  return;
}

