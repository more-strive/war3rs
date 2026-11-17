
void FUN_6f3ddb10(int param_1,int param_2,int param_3)

{
  int iVar1;
  undefined4 uVar2;
  int *in_ECX;
  undefined1 *puVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined1 local_c [4];
  int local_8;
  
  local_8 = in_ECX[0xc];
  if (local_8 == 0) {
    local_8 = FUN_6f038ae0();
  }
  if (((in_ECX[param_1 * 3 + 0x29] & in_ECX[param_1 * 3 + 0x28]) != 0xffffffff) &&
     (iVar1 = FUN_6f044150(), iVar1 != 0)) {
    FUN_6f672a90(in_ECX,0);
    if (param_3 == 0) {
      param_3 = FUN_6f668890();
    }
    FUN_6f02a4b0("ReviveRefundRate",0);
    uVar6 = 0;
    uVar5 = 0;
    uVar4 = 0;
    puVar3 = local_c;
    FUN_6f3fb230(puVar3,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(puVar3);
    uVar2 = FUN_6f052f30();
    FUN_6f23db10(uVar2,uVar4,uVar5,uVar6);
    uVar6 = 0;
    uVar5 = 0;
    uVar4 = 0;
    puVar3 = local_c;
    FUN_6f404910(puVar3,0,0,0);
    FUN_6f053b90();
    FUN_6f0527e0(puVar3);
    uVar2 = FUN_6f052f30();
    FUN_6f23db50(uVar2,uVar4,uVar5,uVar6);
    FUN_6f23d960(iVar1,in_ECX[param_1 + 0x3e],1);
    uVar2 = *(undefined4 *)(iVar1 + 0x30);
    if (param_1 == 0) {
      if ((in_ECX[0x25] == 0) && (in_ECX[0x26] == 0)) {
        FUN_6f23e630(uVar2,1);
        (**(code **)(*in_ECX + 0x314))(param_3,uVar2,0);
      }
      else {
        FUN_6f235360();
        FUN_6f235360();
      }
      FUN_6f400650();
      if (param_2 != 0) {
        FUN_6f65cd10();
      }
    }
    FUN_6f405270(param_1);
    FUN_6f3e4860();
  }
  return;
}

