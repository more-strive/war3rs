
void FUN_6f1f7b40(undefined4 param_1,int param_2)

{
  int iVar1;
  undefined4 uVar2;
  int iVar3;
  
  iVar1 = FUN_6f1d1550();
  if (iVar1 != 0) {
    FUN_6f668890();
    if (param_2 != 0) {
      if ((*(uint *)(iVar1 + 100) & 0x200) == 0) {
        uVar2 = FUN_6f662960();
        FUN_6f23dac0(uVar2);
      }
      *(uint *)(iVar1 + 100) = *(uint *)(iVar1 + 100) | 0x300;
      return;
    }
    if ((*(uint *)(iVar1 + 100) & 0x200) != 0) {
      iVar3 = FUN_6f662960();
      FUN_6f23dac0(-iVar3);
    }
    *(uint *)(iVar1 + 100) = *(uint *)(iVar1 + 100) & 0xfffffcff;
  }
  return;
}

