
void FUN_6f563d20(int param_1,int param_2,int param_3)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int *in_ECX;
  undefined4 *puVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  
  if (in_ECX[0x27] <= param_1) {
    return;
  }
  iVar1 = in_ECX[param_1 + 0x28];
  if (param_2 != 0) {
    if (in_ECX[0xc] == 0) {
      FUN_6f038ae0();
    }
    FUN_6f65fdb0(iVar1);
  }
  if (param_3 == 0) {
    if (in_ECX[0xc] == 0) {
      FUN_6f038ae0();
    }
    param_3 = FUN_6f668890();
  }
  iVar2 = param_3;
  if ((in_ECX[0x2f] & 1 << ((byte)param_1 & 0x1f)) == 0) {
    FUN_6f02a4b0("TrainRefundRate",0);
    puVar4 = &param_3;
    uVar7 = 0;
    uVar6 = 0;
    uVar5 = 0;
    FUN_6f669fc0(puVar4,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(puVar4);
    uVar3 = FUN_6f052f30();
    FUN_6f23db10(uVar3,uVar5,uVar6,uVar7);
    puVar4 = &param_3;
    uVar7 = 0;
    uVar6 = 0;
    uVar5 = 0;
    FUN_6f671320(puVar4,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(puVar4);
    uVar3 = FUN_6f052f30();
    FUN_6f23db50(uVar3,uVar5,uVar6,uVar7);
  }
  else {
    iVar2 = FUN_6f039860();
    FUN_6f039900(iVar2 + 1);
    iVar2 = param_3;
  }
  param_3 = in_ECX[0x27];
  if (param_1 != 0) {
    if (param_3 != 1) {
      (**(code **)(*in_ECX + 0x334))(iVar1,param_1,1);
    }
    goto LAB_6f563eaf;
  }
  if (in_ECX[0x25] == 0) {
    if (in_ECX[0x26] != 0) goto LAB_6f563e62;
    (**(code **)(*in_ECX + 0x314))(iVar2,iVar1,0);
  }
  else {
    FUN_6f235360();
LAB_6f563e62:
    if (in_ECX[0x26] != 0) {
      FUN_6f235360();
    }
  }
  FUN_6f400650();
  if (param_3 == 1) {
    if (in_ECX[0xc] == 0) {
      FUN_6f038ae0();
    }
    FUN_6f358c90();
  }
LAB_6f563eaf:
  FUN_6f23e630(iVar1,0);
  (**(code **)(*in_ECX + 0x340))(param_1);
  FUN_6f3e4860();
  return;
}

