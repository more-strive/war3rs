
void FUN_6f34ce60(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                 undefined4 param_5,undefined4 param_6,int param_7,int param_8,undefined4 param_9,
                 undefined4 param_10)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  
  FUN_6f34f3a0();
  iVar1 = FUN_6f398950(param_2,param_3);
  iVar2 = FUN_6f398950(param_2,param_5);
  if (iVar1 != 0) {
    FUN_6f1c3330(*(undefined2 *)(DAT_6fbe4238 + 0x28));
    iVar3 = FUN_6f272600();
    if (iVar3 == 0) {
      iVar3 = 0;
    }
    else {
      iVar3 = FUN_6f272bc0(param_1);
    }
    iVar4 = 0;
    if (*(int *)(iVar1 + 0x5b4) == 0) {
      iVar4 = iVar3;
    }
    if ((iVar2 == 0) || (iVar5 = iVar3, *(int *)(iVar2 + 0x5b4) != 0)) {
      iVar5 = 0;
    }
    if (*(int *)(iVar1 + 0x5b8) == 0) {
      *(int *)(iVar1 + 0x5b8) = iVar4;
    }
    if ((iVar2 != 0) && (*(int *)(iVar2 + 0x5b8) == 0)) {
      *(int *)(iVar2 + 0x5b8) = iVar5;
    }
    if (param_8 == 0) {
      *(int *)(iVar1 + 0x5a4) = *(int *)(iVar1 + 0x5a4) + 1;
      if (iVar3 != 0) {
        *(int *)(iVar1 + 0x5a8) = *(int *)(iVar1 + 0x5a8) + 1;
      }
    }
    else {
      if (*(int *)(iVar1 + 0x5a4) == 0) {
        iVar2 = 0;
      }
      else {
        iVar2 = *(int *)(iVar1 + 0x5a4) + -1;
        *(int *)(iVar1 + 0x5a4) = iVar2;
      }
      *(int *)(iVar1 + 0x5a4) = iVar2;
      if (iVar3 != 0) {
        if (*(int *)(iVar1 + 0x5a8) == 0) {
          *(undefined4 *)(iVar1 + 0x5a8) = 0;
        }
        else {
          iVar2 = *(int *)(iVar1 + 0x5a8) + -1;
          *(int *)(iVar1 + 0x5a8) = iVar2;
          *(int *)(iVar1 + 0x5a8) = iVar2;
        }
      }
    }
    *(undefined4 *)(iVar1 + 0xc) = param_5;
    *(undefined4 *)(iVar1 + 0x10) = param_4;
    *(undefined4 *)(iVar1 + 0x14) = param_6;
    FUN_6f3af030(param_9,0);
    FUN_6f3af030(param_10,1);
    if (param_7 != 0) {
      *(undefined4 *)(iVar1 + 0x5b0) = 1;
    }
  }
  return;
}

