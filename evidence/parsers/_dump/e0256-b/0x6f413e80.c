
void FUN_6f413e80(int param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  uint uVar4;
  
  iVar2 = DAT_6fbe4238;
  if (param_1 == 0) {
    if (*(int *)(in_ECX + 0x30) == 0) {
      FUN_6f038ae0();
    }
    iVar1 = FUN_6f668890();
    iVar2 = FUN_6f1cce70(*(undefined1 *)(iVar1 + 0x30),*(undefined2 *)(iVar2 + 0x28));
    if (iVar2 != 0) {
      if (*(int *)(in_ECX + 0x30) == 0) {
        FUN_6f038ae0();
      }
      iVar2 = thunk_FUN_6f31f800();
      if ((iVar2 != 0) && (uVar4 = 0, *(int *)(iVar1 + 0x2b0) != 0)) {
        do {
          iVar2 = FUN_6f247c30(uVar4);
          if (iVar2 != 0) {
            uVar3 = FUN_6f667a20();
            FUN_6f359c00(uVar3);
            FUN_6f359c30(1);
          }
          uVar4 = uVar4 + 1;
        } while (uVar4 < *(uint *)(iVar1 + 0x2b0));
      }
    }
  }
  return;
}

