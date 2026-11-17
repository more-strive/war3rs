
void FUN_6f314000(void)

{
  int iVar1;
  uint uVar2;
  int in_EDX;
  uint uVar3;
  ushort local_8 [2];
  
  FUN_6f04d3b0(in_EDX + 0x18);
  FUN_6f04d420(local_8);
  uVar2 = (uint)local_8[0];
  FUN_6f314730(uVar2);
  uVar3 = 0;
  if (uVar2 != 0) {
    do {
      iVar1 = *(int *)(in_EDX + 0x24) + uVar3 * 8;
      FUN_6f04d4f0(iVar1);
      FUN_6f04d4f0(iVar1 + 4);
      uVar3 = uVar3 + 1;
    } while (uVar3 < uVar2);
  }
  return;
}

