
int FUN_6f3e00c0(int param_1,undefined4 param_2,int *param_3,undefined4 param_4)

{
  undefined1 uVar1;
  undefined4 uVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int *piVar6;
  int iVar7;
  int iVar8;
  int *in_ECX;
  int *piVar9;
  uint uVar10;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e5b00;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  iVar3 = FUN_6f668890();
  uVar1 = *(undefined1 *)(iVar3 + 0x30);
  iVar4 = FUN_6f400020();
  local_8 = 0;
  piVar9 = (int *)0x0;
  if (param_3 != (int *)0x0) {
    FUN_6f667470();
    (**(code **)(*param_3 + 0x1c))();
    iVar5 = FUN_6f02fbf0();
    if (iVar5 != 0) {
      param_3[1] = param_3[1] + 1;
      piVar9 = param_3;
    }
  }
  local_8 = 1;
  if (piVar9 != (int *)0x0) {
    iVar5 = FUN_6f037350();
    if (iVar5 != 0) {
      iVar7 = 0;
      if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
        iVar7 = iVar5;
      }
      if ((iVar7 != 0) && (*(int *)(iVar7 + 0x20) == 0)) {
        if ((param_1 != 0xd0009) || (iVar4 == 0)) {
          iVar5 = in_ECX[0xc];
          if (iVar5 == 0) {
            iVar5 = FUN_6f038ae0();
          }
          uVar2 = *(undefined4 *)(iVar5 + 0x30);
          iVar5 = FUN_6f3ffff0(param_1);
          if (iVar5 != 0) {
            iVar5 = thunk_FUN_6f31f800();
            if (iVar5 != 0) {
              iVar5 = FUN_6f3dd040(param_1,uVar2);
              if (iVar5 != 0) {
                if (param_1 == 0xd0047) {
                  uVar10 = FUN_6f247c70(piVar9);
                }
                else {
                  uVar10 = param_1 - 0xd003b;
                }
                if (uVar10 != 0xffffffff) {
                  iVar5 = FUN_6f1cce70(uVar1,param_2);
                  if ((iVar5 != 0) && (uVar10 < *(uint *)(iVar3 + 0x2b0))) {
                    piVar6 = (int *)FUN_6f247c30(uVar10);
                    if (piVar9 == piVar6) {
                      iVar5 = FUN_6f23e5e0(uVar10);
                      if (iVar5 == 0) {
                        iVar5 = 0x15;
                        goto LAB_6f3e02f0;
                      }
                      iVar5 = (**(code **)(*in_ECX + 0x348))(uVar1,piVar9);
                      if (iVar5 != 0) goto LAB_6f3e02f0;
                      iVar5 = FUN_6f662960();
                      if (iVar5 != 0) {
                        iVar7 = FUN_6f247d20();
                        iVar8 = FUN_6f029ec0();
                        if (iVar8 < iVar5 + iVar7) {
                          iVar5 = 7;
                          goto LAB_6f3e02f0;
                        }
                      }
                      if (iVar4 == 0) {
                        iVar3 = (**(code **)(*in_ECX + 0x310))(iVar3,piVar9[0xc]);
                        if (iVar3 == 0) {
                          iVar5 = 3;
                          goto LAB_6f3e02f0;
                        }
                      }
                      goto LAB_6f3e01bd;
                    }
                  }
                }
                goto LAB_6f3e02eb;
              }
            }
          }
          iVar5 = FUN_6f3df550(param_1,param_2,param_4);
          goto LAB_6f3e02f0;
        }
        iVar3 = FUN_6f1cce70(uVar1,param_2);
        if (iVar3 != 0) {
LAB_6f3e01bd:
          iVar5 = 0;
          goto LAB_6f3e02f0;
        }
      }
    }
  }
LAB_6f3e02eb:
  iVar5 = 0xdd;
LAB_6f3e02f0:
  local_8 = 0xffffffff;
  if (piVar9 != (int *)0x0) {
    piVar6 = piVar9 + 1;
    *piVar6 = *piVar6 + -1;
    if (*piVar6 == 0) {
      (**(code **)*piVar9)();
    }
  }
  ExceptionList = local_10;
  return iVar5;
}

